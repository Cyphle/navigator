//! The gateway binary, run in a temporary working directory whose `config/config.yml` points to
//! the stub navigator. Killed when dropped.

use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use std::{fs, thread};

pub(crate) struct GatewayProcess {
    child: Child,
    port: u16,
    working_dir: PathBuf,
}

impl GatewayProcess {
    pub(crate) fn start(navigator_url: &str) -> Self {
        // An ephemeral port, freed right before the gateway binds it.
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let working_dir =
            std::env::temp_dir().join(format!("gateway-it-{}-{port}", std::process::id()));
        fs::create_dir_all(working_dir.join("config")).unwrap();
        fs::write(
            working_dir.join("config/config.yml"),
            format!(
                "server:\n  host: 127.0.0.1\n  port: {port}\n  body_limit_bytes: 1048576\n\
                 navigator:\n  url: {navigator_url}\n  upstream_timeout_seconds: 5\n"
            ),
        )
        .unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_gateway"))
            .current_dir(&working_dir)
            .env_remove("APP_PROFILE")
            .spawn()
            .expect("gateway starts");
        let gateway = Self {
            child,
            port,
            working_dir,
        };
        gateway.wait_until_listening();
        gateway
    }

    pub(crate) fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn wait_until_listening(&self) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while TcpStream::connect(("127.0.0.1", self.port)).is_err() {
            assert!(Instant::now() < deadline, "gateway did not start in time");
            thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for GatewayProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.working_dir);
    }
}
