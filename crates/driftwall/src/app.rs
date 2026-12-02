//! Application state and the winit event loop handler.

use crate::config::Config;
use crate::platform;
use crate::tray::{Action, Tray};
use driftwall_core::{library, wgpu, FrameInput, Gpu, Wallpaper, WallpaperSurface};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tray_icon::menu::MenuId;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::monitor::MonitorHandle;
use winit::window::{Window, WindowId};

/// How often monitors / full-screen apps are re-checked.
const HOUSEKEEPING: Duration = Duration::from_secs(1);
/// Cursor smoothing factor per frame (0..1).
const MOUSE_EASE: f32 = 0.08;

pub enum UserEvent {
    Menu(MenuId),
}

/// One wallpaper window per monitor.
struct Output {
    window: Arc<Window>,
    surface: WallpaperSurface,
    monitor_key: String,
    occluded: bool,
    covered: bool,
    mouse: [f32; 2],
}

impl Output {
    fn visible(&self) -> bool {
        !self.occluded && !self.covered
    }
}

/// Animation clock that stops while nothing is rendered, so a paused
/// wallpaper resumes exactly where it left off.
struct Clock {
    elapsed: Duration,
    running_since: Option<Instant>,
}

impl Clock {
    fn time(&self, now: Instant) -> f32 {
        let running = self.running_since.map_or(Duration::ZERO, |s| now - s);
        (self.elapsed + running).as_secs_f32()
    }
    fn resume(&mut self, now: Instant) {
        self.running_since.get_or_insert(now);
    }
    fn pause(&mut self, now: Instant) {
        if let Some(since) = self.running_since.take() {
            self.elapsed += now - since;
        }
    }
}

pub struct App {
    config: Config,
    library: Vec<Wallpaper>,
    instance: wgpu::Instance,
    gpu: Option<Gpu>,
    outputs: Vec<Output>,
    tray: Option<Tray>,
    clock: Clock,
    next_frame: Instant,
    next_housekeeping: Instant,
}

impl App {
    pub fn new() -> Self {
        let config = Config::load();
        Config::ensure_shader_dir();
        let now = Instant::now();
        Self {
            library: load_library(),
            config,
            instance: Gpu::create_instance(),
            gpu: None,
            outputs: Vec::new(),
            tray: None,
            clock: Clock {
                elapsed: Duration::ZERO,
                running_since: None,
            },
            next_frame: now,
            next_housekeeping: now + HOUSEKEEPING,
        }
    }

    fn current_wallpaper(&self) -> &Wallpaper {
        self.library
            .iter()
            .find(|w| w.id == self.config.wallpaper)
            .unwrap_or(&self.library[0])
    }

    /// (Re)creates one wallpaper window per connected monitor.
    fn build_outputs(&mut self, event_loop: &ActiveEventLoop) {
        self.outputs.clear();
        let monitors: Vec<MonitorHandle> = event_loop.available_monitors().collect();
        for monitor in monitors {
            if let Err(e) = self.add_output(event_loop, monitor) {
                log::error!("could not create wallpaper window: {e}");
            }
        }
        self.apply_wallpaper();
    }

    fn add_output(
        &mut self,
        event_loop: &ActiveEventLoop,
        monitor: MonitorHandle,
    ) -> Result<(), String> {
        let sf = monitor.scale_factor();
        #[allow(unused_mut)]
        let mut attrs = Window::default_attributes()
            .with_title("Driftwall")
            .with_decorations(false)
            .with_resizable(false)
            .with_visible(false)
            .with_position(monitor.position().to_logical::<f64>(sf))
            .with_inner_size(monitor.size().to_logical::<f64>(sf));
        #[cfg(windows)]
        {
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs = attrs.with_skip_taskbar(true);
        }

        let window = Arc::new(event_loop.create_window(attrs).map_err(|e| e.to_string())?);
        platform::attach_to_desktop(&window, &monitor);
        window.set_visible(true);

        let surface = self
            .instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        if self.gpu.is_none() {
            self.gpu = Some(Gpu::new(&self.instance, &surface)?);
        }
        let gpu = self.gpu.as_ref().expect("gpu initialised");
        let size = window.inner_size();
        let scale = self.config.effective_render_scale(window.scale_factor());
        let surface = WallpaperSurface::new(gpu, surface, size.width, size.height, scale);

        self.outputs.push(Output {
            window,
            surface,
            monitor_key: monitor_key(&monitor),
            occluded: false,
            covered: false,
            mouse: [0.5, 0.5],
        });
        Ok(())
    }

    /// Compiles the selected wallpaper for every monitor, falling back to the
    /// first built-in if a user shader is broken.
    fn apply_wallpaper(&mut self) {
        let Some(gpu) = &self.gpu else { return };
        let wallpaper = self.current_wallpaper().clone();
        for output in &mut self.outputs {
            if let Err(e) = output.surface.set_wallpaper(gpu, &wallpaper) {
                log::error!("{e}");
                let fallback = &self.library[0];
                if let Err(e) = output.surface.set_wallpaper(gpu, fallback) {
                    log::error!("built-in shader failed: {e}");
                }
            }
        }
        log::info!("wallpaper: {}", wallpaper.name);
    }

    fn handle_action(&mut self, action: Action, event_loop: &ActiveEventLoop) {
        match action {
            Action::SelectWallpaper(id) => {
                self.config.wallpaper = id;
                self.config.paused = false;
                self.apply_wallpaper();
            }
            Action::TogglePause => self.config.paused = !self.config.paused,
            Action::SetFps(fps) => self.config.fps = fps,
            Action::OpenShaderFolder => platform::open_folder(&Config::ensure_shader_dir()),
            Action::ReloadShaders => {
                self.library = load_library();
                if let Some(tray) = &mut self.tray {
                    tray.rebuild(&self.library, &self.config);
                }
                self.apply_wallpaper();
            }
            Action::Quit => {
                self.config.save();
                self.outputs.clear();
                platform::restore_desktop();
                event_loop.exit();
                return;
            }
        }
        self.config.save();
        if let Some(tray) = &self.tray {
            tray.sync(&self.config);
        }
        self.next_frame = Instant::now();
    }

    /// Low-frequency checks: monitor hot-plug and full-screen apps.
    fn housekeeping(&mut self, event_loop: &ActiveEventLoop) {
        let mut current: Vec<String> = event_loop
            .available_monitors()
            .map(|m| monitor_key(&m))
            .collect();
        let mut known: Vec<String> = self.outputs.iter().map(|o| o.monitor_key.clone()).collect();
        current.sort();
        known.sort();
        if current != known {
            log::info!("monitor layout changed, rebuilding wallpaper windows");
            self.build_outputs(event_loop);
        }
        for output in &mut self.outputs {
            let covered = platform::covered_by_fullscreen_app(&output.window);
            if covered != output.covered {
                log::debug!(
                    "{}: covered by full-screen app = {covered}",
                    output.monitor_key
                );
                output.covered = covered;
            }
        }
    }

    fn render_frame(&mut self, now: Instant) {
        let Some(gpu) = &self.gpu else { return };
        let time = self.clock.time(now);
        for output in self.outputs.iter_mut().filter(|o| o.visible()) {
            if let Some(target) = platform::cursor_in_window(&output.window) {
                output.mouse[0] += (target[0] - output.mouse[0]) * MOUSE_EASE;
                output.mouse[1] += (target[1] - output.mouse[1]) * MOUSE_EASE;
            }
            let input = FrameInput {
                time,
                mouse: output.mouse,
            };
            output
                .surface
                .render(gpu, input, output.window.scale_factor() as f32);
        }
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if !self.outputs.is_empty() {
            return;
        }
        self.build_outputs(event_loop);
        if self.gpu.is_none() {
            log::error!("no GPU available, exiting");
            event_loop.exit();
            return;
        }
        match Tray::new(&self.library, &self.config) {
            Ok(tray) => self.tray = Some(tray),
            Err(e) => log::error!("could not create tray icon: {e}"),
        }
    }

    fn window_event(&mut self, _event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(output) = self.outputs.iter_mut().find(|o| o.window.id() == id) else {
            return;
        };
        match event {
            WindowEvent::Resized(size) => {
                if let Some(gpu) = &self.gpu {
                    output.surface.resize(gpu, size.width, size.height);
                }
            }
            WindowEvent::Occluded(occluded) => {
                log::debug!("{}: occluded = {occluded}", output.monitor_key);
                output.occluded = occluded;
            }
            _ => {}
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Menu(id) => {
                let action = self.tray.as_ref().and_then(|t| t.action_for(&id));
                if let Some(action) = action {
                    self.handle_action(action, event_loop);
                }
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        if now >= self.next_housekeeping {
            self.housekeeping(event_loop);
            self.next_housekeeping = now + HOUSEKEEPING;
        }

        let active = !self.config.paused && self.outputs.iter().any(Output::visible);
        if !active {
            self.clock.pause(now);
            event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_housekeeping));
            return;
        }

        self.clock.resume(now);
        if now >= self.next_frame {
            self.render_frame(now);
            let frame = Duration::from_secs_f64(1.0 / self.config.fps.max(1) as f64);
            self.next_frame += frame;
            if self.next_frame < now {
                self.next_frame = now + frame;
            }
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            self.next_frame.min(self.next_housekeeping),
        ));
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.outputs.clear();
        platform::restore_desktop();
    }
}

fn load_library() -> Vec<Wallpaper> {
    let mut lib = library::builtins();
    lib.extend(library::load_dir(&Config::shader_dir()));
    lib
}

fn monitor_key(m: &MonitorHandle) -> String {
    format!("{:?}@{:?}/{:?}", m.name(), m.position(), m.size())
}
