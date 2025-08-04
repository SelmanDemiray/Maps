use iced::{Application, Settings, window, Size};
use log::info;

mod app;
mod result;

use app::StreetVisualizerApp;
use result::Result;

#[cfg(windows)]
fn setup_windows_gui() {
    // Hide console window if it exists
    unsafe {
        use winapi::um::wincon::GetConsoleWindow;
        use winapi::um::winuser::{ShowWindow, SW_HIDE};
        
        let console_window = GetConsoleWindow();
        if !console_window.is_null() {
            ShowWindow(console_window, SW_HIDE);
        }
    }
}

fn setup_logging() {
    // On Windows GUI mode, we might not have a console, so configure logging differently
    #[cfg(windows)]
    {
        // For Windows GUI apps, log to file instead of console
        use std::fs::OpenOptions;
        use std::io::Write;
        
        if let Ok(mut log_file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open("street_visualizer.log")
        {
            let _ = writeln!(log_file, "Starting Kingston Street Visualizer");
        }
        
        // Try to initialize env_logger, but don't panic if it fails
        let _ = env_logger::try_init();
    }
    
    #[cfg(not(windows))]
    {
        env_logger::init();
    }
}

fn main() -> Result<()> {
    #[cfg(windows)]
    setup_windows_gui();
    
    setup_logging();
    
    // Use a fallback logging approach for GUI mode
    #[cfg(windows)]
    {
        // Log to file since console might not be available
        if let Ok(mut log_file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("street_visualizer.log")
        {
            use std::io::Write;
            let _ = writeln!(log_file, "Starting Kingston Street Visualizer GUI");
        }
    }
    
    #[cfg(not(windows))]
    info!("Starting Kingston Street Visualizer");

    let settings = Settings {
        window: window::Settings {
            size: Size::new(1200.0, 800.0),
            position: window::Position::Centered,
            min_size: Some(Size::new(800.0, 600.0)),
            ..Default::default()
        },
        ..Default::default()
    };

    StreetVisualizerApp::run(settings)
        .map_err(|e| result::Error::Iced(e.to_string()))?;

    Ok(())
}
