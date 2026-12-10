use rad_tools_dcm_file_sort::{ServiceState, create_sample_config, run_service};
use std::sync::Arc;
use std::thread;
use tracing::{debug, error, info, trace};
use windows_services::Command;

#[cfg(windows)]
fn main() {
    let config_dir = std::env::current_exe()
        .expect("Failed to get the current executable path")
        .parent()
        .expect("Failed to get the parent directory of the executable")
        .to_path_buf();
    let config_path = config_dir.join("config.toml");
    if !config_path.exists() {
        create_sample_config(&config_path).expect("Failed to create a sample configuration file");
        println!(
            "Configuration file not found at {}, I'll create a default one for you. Please edit it and restart the service.",
            config_path.display()
        );
        std::process::exit(0)
    }

    // Setup tracing subscriber to log to a file
    let log_path = config_dir.join("service.log");
    let file_appender = tracing_appender::rolling::never(&config_dir, "service.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);
    let subscriber = tracing_subscriber::fmt()
        .with_target(true)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .with_ansi(false)
        .with_writer(non_blocking);
    subscriber.init();

    // Load the configuration
    let config_content =
        std::fs::read_to_string(&config_path).expect("Failed to read the configuration file");
    let config: rad_tools_dcm_file_sort::Config =
        toml::from_str(&config_content).expect("Failed to parse the configuration file");
    let config = Arc::new(config);

    let mut workers = Vec::new();

    let result = windows_services::Service::new()
        .can_stop()
        .run(|_service, command| {
            info!("Received command: {:?}", command);

            match command {
                Command::Start => {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let config = Arc::clone(&config);
                    let t = thread::spawn(move || {
                        // Load the configuration
                        // let config = rad_tools_dcm_file_sort::Config::
                        // Start the internal service
                        run_service(&config, rx).expect("Service failed");
                    });
                    workers.push((tx, t));
                }
                Command::Stop => {
                    for (tx, _) in &workers {
                        if let Err(e) = tx.send(ServiceState::RequestToStop) {
                            error!("Failed to send stop request over channel: {}", e);
                        }
                    }
                    for (_, worker) in workers.drain(..) {
                        if let Err(e) = worker.join() {
                            error!("Failed to join worker thread: {:?}", e);
                        }
                    }
                }
                Command::Pause => {
                    debug!("Pause command is not implemented for this service.");
                }
                Command::Resume => {
                    debug!("Resume command is not implemented for this service.");
                }
                Command::Extended(ec) => {
                    trace!(
                        "Extended command {:?} is not implemented for this service.",
                        ec
                    );
                }
            }
        });

    if result.is_err() {
        println!(
            r#"Use service control manager to start service.

Install:
    > sc create ServiceName binPath= "{}"

Start:
    > sc start ServiceName

Query status:
    > sc query ServiceName

Stop:
    > sc stop ServiceName

Delete (uninstall):
    > sc delete ServiceName

Log:
    {}
"#,
            std::env::current_exe().unwrap().display(),
            log_path.display()
        );
    }
}

#[cfg(not(windows))]
fn main() {
    panic!("This service is only intended to run on Windows");
}
