use atk_hal::{DualHandleHid, Win32MouseSettings, enumerate_atk_devices, get_win32_mouse_settings};
use atk_protocol::{
    BatteryInfo, BitMouseDriver, DeviceIdentity, DpiStage, LodLevel, MouseConfig, PollingRate,
    SensorMode, find_bitmouse_interface,
};
use std::sync::{
    Arc, Mutex,
    mpsc::{self, Receiver, Sender},
};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionState {
    Searching,
    Connected,
    Sleeping,
    Disconnected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone)]
pub struct StatusToast {
    pub message: String,
    pub kind: ToastKind,
    pub created_at: Instant,
}

#[derive(Debug, Clone)]
pub struct DeviceSnapshot {
    pub state: ConnectionState,
    pub identity: Option<DeviceIdentity>,
    pub battery: BatteryInfo,
    pub config: MouseConfig,
    pub win32: Win32MouseSettings,
    pub last_toast: Option<StatusToast>,
    pub busy: bool,
}

impl Default for DeviceSnapshot {
    fn default() -> Self {
        Self {
            state: ConnectionState::Searching,
            identity: None,
            battery: BatteryInfo::default(),
            config: MouseConfig::default(),
            win32: get_win32_mouse_settings(),
            last_toast: None,
            busy: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum DeviceCommand {
    RefreshNow,
    SetProfile(u8),
    SetPollingRate(PollingRate),
    SetDpiStage(DpiStage),
    SetLod(LodLevel),
    SetMotionSync(bool),
    SetRippleControl(bool),
    SetLinearCorrection(bool),
    SetDebounceMs(u8),
    SetSleepTimeSec(u16),
    SetSensorMode(SensorMode),
    SetWin32PointerSpeed(u32),
    SetWin32WheelLines(u32),
    SetWin32WheelPage(bool),
    SetWin32EnhancePrecision(bool),
    Shutdown,
}

pub struct DeviceWorker {
    tx: Sender<DeviceCommand>,
    snapshot: Arc<Mutex<DeviceSnapshot>>,
}

impl DeviceWorker {
    pub fn spawn(repaint_cb: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (tx, rx) = mpsc::channel::<DeviceCommand>();
        let snapshot = Arc::new(Mutex::new(DeviceSnapshot::default()));
        let snap_clone = Arc::clone(&snapshot);

        thread::Builder::new()
            .name("atk-device-worker".to_string())
            .spawn(move || worker_loop(rx, snap_clone, repaint_cb))
            .expect("spawn device worker thread");

        Self { tx, snapshot }
    }

    pub fn send(&self, cmd: DeviceCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn snapshot(&self) -> DeviceSnapshot {
        self.snapshot
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }
}

impl Drop for DeviceWorker {
    fn drop(&mut self) {
        let _ = self.tx.send(DeviceCommand::Shutdown);
    }
}

fn push_toast(snap: &Arc<Mutex<DeviceSnapshot>>, kind: ToastKind, msg: impl Into<String>) {
    if let Ok(mut g) = snap.lock() {
        g.last_toast = Some(StatusToast {
            message: msg.into(),
            kind,
            created_at: Instant::now(),
        });
    }
}

fn worker_loop(
    rx: Receiver<DeviceCommand>,
    snapshot: Arc<Mutex<DeviceSnapshot>>,
    repaint: Arc<dyn Fn() + Send + Sync>,
) {
    let mut driver: Option<(BitMouseDriver<DualHandleHid>, atk_hal::HidDeviceSummary)> = None;
    let mut last_scan = Instant::now() - Duration::from_secs(10);
    let mut last_battery_poll = Instant::now();

    loop {
        // 1. Drain any pending UI commands (blocking up to 150ms so CPU stays near 0%)
        match rx.recv_timeout(Duration::from_millis(150)) {
            Ok(DeviceCommand::Shutdown) => break,
            Ok(cmd) => {
                handle_command(cmd, &mut driver, &snapshot, &repaint);
                last_battery_poll = Instant::now();
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }

        // 2. If disconnected, scan for USB/2.4G devices every 2 seconds
        if driver.is_none() && last_scan.elapsed() >= Duration::from_secs(2) {
            last_scan = Instant::now();
            if let Some((drv, summary, id, bat, cfg)) = try_connect_bitmouse() {
                if let Ok(mut g) = snapshot.lock() {
                    g.state = if bat.online {
                        ConnectionState::Connected
                    } else {
                        ConnectionState::Sleeping
                    };
                    g.identity = Some(id);
                    g.battery = bat;
                    g.config = cfg;
                    g.win32 = get_win32_mouse_settings();
                }
                driver = Some((drv, summary));
                last_battery_poll = Instant::now();
                repaint();
            } else if let Ok(mut g) = snapshot.lock() {
                if g.state == ConnectionState::Searching {
                    g.state = ConnectionState::Disconnected;
                    repaint();
                }
            }
        }

        // 3. Periodic battery & online status poll (3s while sleeping so wake-up is instant, 15s while active)
        if let Some((ref mut drv, ref summary)) = driver {
            let currently_sleeping = snapshot
                .lock()
                .map(|g| g.state == ConnectionState::Sleeping)
                .unwrap_or(false);
            let poll_interval = if currently_sleeping {
                Duration::from_secs(3)
            } else {
                Duration::from_secs(15)
            };
            if last_battery_poll.elapsed() >= poll_interval {
                last_battery_poll = Instant::now();
                if currently_sleeping {
                    if let Ok((id, bat, cfg)) = drv.read_full_snapshot(summary) {
                        if bat.online {
                            if let Ok(mut g) = snapshot.lock() {
                                g.identity = Some(id);
                                g.battery = bat;
                                g.config = cfg;
                                g.state = ConnectionState::Connected;
                            }
                            repaint();
                        }
                    }
                } else {
                    match drv.get_battery() {
                        Ok(bat) => {
                            if let Ok(mut g) = snapshot.lock() {
                                g.battery = bat;
                                g.state = if bat.online {
                                    ConnectionState::Connected
                                } else {
                                    ConnectionState::Sleeping
                                };
                            }
                            repaint();
                        }
                        Err(_) => {
                            // Device likely unplugged; drop driver so hotplug re-scans
                            driver = None;
                            if let Ok(mut g) = snapshot.lock() {
                                g.state = ConnectionState::Disconnected;
                                g.identity = None;
                            }
                            repaint();
                        }
                    }
                }
            }
        }
    }
}

fn try_connect_bitmouse() -> Option<(
    BitMouseDriver<DualHandleHid>,
    atk_hal::HidDeviceSummary,
    DeviceIdentity,
    BatteryInfo,
    MouseConfig,
)> {
    let devices = enumerate_atk_devices().ok()?;
    let iface = find_bitmouse_interface(&devices)?.clone();
    let hid = DualHandleHid::open(&iface.path).ok()?;
    let wired = iface.pid == 0x1224;
    let mut drv = BitMouseDriver::new(hid, wired);
    let (id, bat, cfg) = drv.read_full_snapshot(&iface).ok()?;
    Some((drv, iface, id, bat, cfg))
}

fn handle_command(
    cmd: DeviceCommand,
    driver: &mut Option<(BitMouseDriver<DualHandleHid>, atk_hal::HidDeviceSummary)>,
    snapshot: &Arc<Mutex<DeviceSnapshot>>,
    repaint: &Arc<dyn Fn() + Send + Sync>,
) {
    // Win32 commands work even without a mouse connected
    match cmd {
        DeviceCommand::SetWin32PointerSpeed(v) => {
            if atk_hal::set_pointer_speed(v) {
                if let Ok(mut g) = snapshot.lock() {
                    g.win32.pointer_speed = v;
                }
                push_toast(snapshot, ToastKind::Success, format!("Velocidad del puntero: {v}/20"));
                repaint();
            }
            return;
        }
        DeviceCommand::SetWin32WheelLines(v) => {
            if atk_hal::set_wheel_scroll_lines(v) {
                if let Ok(mut g) = snapshot.lock() {
                    g.win32.wheel_scroll_lines = v;
                    g.win32.wheel_scroll_page = false;
                }
                push_toast(snapshot, ToastKind::Success, format!("Líneas de rueda: {v}"));
                repaint();
            }
            return;
        }
        DeviceCommand::SetWin32WheelPage(is_page) => {
            let lines = if is_page {
                u32::MAX
            } else {
                snapshot
                    .lock()
                    .map(|g| g.win32.wheel_scroll_lines.max(1))
                    .unwrap_or(3)
            };
            if atk_hal::set_wheel_scroll_lines(lines) {
                if let Ok(mut g) = snapshot.lock() {
                    g.win32.wheel_scroll_page = is_page;
                }
                push_toast(
                    snapshot,
                    ToastKind::Success,
                    if is_page {
                        "Rueda: desplazar una página"
                    } else {
                        "Rueda: desplazar por líneas"
                    },
                );
                repaint();
            }
            return;
        }
        DeviceCommand::SetWin32EnhancePrecision(en) => {
            if atk_hal::set_enhance_pointer_precision(en) {
                if let Ok(mut g) = snapshot.lock() {
                    g.win32.enhance_pointer_precision = en;
                }
                push_toast(
                    snapshot,
                    ToastKind::Success,
                    if en {
                        "Aceleración de Windows activada"
                    } else {
                        "Aceleración de Windows desactivada"
                    },
                );
                repaint();
            }
            return;
        }
        DeviceCommand::RefreshNow => {
            if let Ok(mut g) = snapshot.lock() {
                g.busy = true;
                g.win32 = get_win32_mouse_settings();
            }
            repaint();

            if let Some((drv, summary)) = driver.as_mut() {
                match drv.read_full_snapshot(summary) {
                    Ok((id, bat, cfg)) => {
                        if let Ok(mut g) = snapshot.lock() {
                            g.identity = Some(id);
                            g.battery = bat;
                            g.config = cfg;
                            g.state = if bat.online {
                                ConnectionState::Connected
                            } else {
                                ConnectionState::Sleeping
                            };
                            g.busy = false;
                        }
                        push_toast(snapshot, ToastKind::Info, "Estado actualizado desde el ratón");
                    }
                    Err(_) => {
                        *driver = None;
                        if let Ok(mut g) = snapshot.lock() {
                            g.state = ConnectionState::Disconnected;
                            g.identity = None;
                            g.busy = false;
                        }
                    }
                }
            } else if let Some((drv, summary, id, bat, cfg)) = try_connect_bitmouse() {
                if let Ok(mut g) = snapshot.lock() {
                    g.identity = Some(id);
                    g.battery = bat;
                    g.config = cfg;
                    g.state = if bat.online {
                        ConnectionState::Connected
                    } else {
                        ConnectionState::Sleeping
                    };
                    g.busy = false;
                }
                *driver = Some((drv, summary));
                push_toast(snapshot, ToastKind::Success, "Dispositivo detectado");
            } else {
                if let Ok(mut g) = snapshot.lock() {
                    g.state = ConnectionState::Disconnected;
                    g.busy = false;
                }
                push_toast(snapshot, ToastKind::Info, "No se detectó ningún receptor ATK");
            }
            repaint();
            return;
        }
        DeviceCommand::Shutdown => return,
        _ => {}
    }

    let Some((drv, summary)) = driver.as_mut() else {
        push_toast(snapshot, ToastKind::Error, "Conecta el ratón para aplicar cambios");
        repaint();
        return;
    };

    if let Ok(mut g) = snapshot.lock() {
        g.busy = true;
    }
    repaint();

    let res: Result<String, atk_protocol::ProtocolError> = match cmd {
        DeviceCommand::SetProfile(idx) => {
            drv.set_profile(idx).and_then(|_| {
                let (_, bat, cfg) = drv.read_full_snapshot(summary)?;
                if let Ok(mut g) = snapshot.lock() {
                    g.battery = bat;
                    g.config = cfg;
                }
                Ok(format!("Perfil integrado {} activado", idx + 1))
            })
        }
        DeviceCommand::SetPollingRate(rate) => drv.set_polling_rate(rate).map(|_| {
            if let Ok(mut g) = snapshot.lock() {
                g.config.polling_rate = rate;
            }
            format!("Tasa de sondeo: {}", rate.short_label())
        }),
        DeviceCommand::SetDpiStage(stage) => drv.set_dpi_stage(stage).map(|_| {
            if let Ok(mut g) = snapshot.lock() {
                if let Some(slot) = g.config.dpi_stages.get_mut(stage.index as usize) {
                    *slot = stage;
                }
                g.config.active_dpi_index = stage.index;
                g.config.current_dpi = stage.x_dpi;
            }
            format!("DPI nivel {} actualizado ({} DPI)", stage.index + 1, stage.x_dpi)
        }),
        DeviceCommand::SetLod(lod) => drv.set_lod(lod).map(|_| {
            if let Ok(mut g) = snapshot.lock() {
                g.config.lod = lod;
            }
            format!("Altura de despegue (LOD): {}", lod.label_es())
        }),
        DeviceCommand::SetMotionSync(en) => drv.set_motion_sync(en).map(|_| {
            if let Ok(mut g) = snapshot.lock() {
                g.config.motion_sync = en;
            }
            format!("Motion Sync {}", if en { "activado" } else { "desactivado" })
        }),
        DeviceCommand::SetRippleControl(en) => drv.set_ripple_control(en).map(|_| {
            if let Ok(mut g) = snapshot.lock() {
                g.config.ripple_control = en;
            }
            format!(
                "Control de ondulación {}",
                if en { "activado" } else { "desactivado" }
            )
        }),
        DeviceCommand::SetLinearCorrection(en) => drv.set_linear_correction(en).map(|_| {
            let actual = drv
                .get_current_config()
                .map(|c| c.linear_correction)
                .unwrap_or(en);
            if let Ok(mut g) = snapshot.lock() {
                g.config.linear_correction = actual;
            }
            format!(
                "Corrección de línea recta {}",
                if actual { "activada" } else { "desactivada" }
            )
        }),
        DeviceCommand::SetDebounceMs(ms) => drv.set_debounce_ms(ms).map(|_| {
            if let Ok(mut g) = snapshot.lock() {
                g.config.debounce_ms = ms;
            }
            format!("Tiempo antirrebote: {ms} ms")
        }),
        DeviceCommand::SetSleepTimeSec(sec) => drv.set_sleep_time_sec(sec).map(|_| {
            if let Ok(mut g) = snapshot.lock() {
                g.config.sensor_sleep_sec = sec;
            }
            format!("Suspensión del sensor: {sec} s")
        }),
        DeviceCommand::SetSensorMode(mode) => drv.set_sensor_mode(mode).map(|_| {
            if let Ok(mut g) = snapshot.lock() {
                g.config.sensor_mode = mode;
            }
            format!("Modo de sensor: {}", mode.label_es())
        }),
        _ => Ok(String::new()),
    };

    if let Ok(mut g) = snapshot.lock() {
        g.busy = false;
    }

    match res {
        Ok(msg) if !msg.is_empty() => push_toast(snapshot, ToastKind::Success, msg),
        Ok(_) => {}
        Err(e) => push_toast(snapshot, ToastKind::Error, format!("Error: {e}")),
    }
    repaint();
}
