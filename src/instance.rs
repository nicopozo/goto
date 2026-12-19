#[cfg(unix)]
mod imp {
    use std::io::Write;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::PathBuf;

    use crate::config::config_path;

    pub struct InstanceGuard {
        listener: UnixListener,
        path: PathBuf,
    }

    fn socket_path() -> PathBuf {
        config_path().with_file_name("goto.sock")
    }

    /// Si ya hay otra instancia corriendo, le pide que se muestre y devuelve `None`.
    /// Si no, toma el lock creando el socket y devuelve `Some(guard)`.
    pub fn acquire_or_signal() -> Option<InstanceGuard> {
        let path = socket_path();

        if let Ok(mut stream) = UnixStream::connect(&path) {
            let _ = stream.write_all(b"show\n");
            return None;
        }

        // Socket huérfano (por ejemplo tras un crash) o no existente.
        let _ = std::fs::remove_file(&path);
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        match UnixListener::bind(&path) {
            Ok(listener) => {
                let _ = listener.set_nonblocking(true);
                Some(InstanceGuard { listener, path })
            }
            Err(_) => None,
        }
    }

    impl InstanceGuard {
        /// Devuelve `true` si otra instancia pidió mostrar esta ventana.
        pub fn poll_show(&self) -> bool {
            let mut should_show = false;
            while let Ok((_stream, _addr)) = self.listener.accept() {
                should_show = true;
            }
            should_show
        }
    }

    impl Drop for InstanceGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

#[cfg(not(unix))]
mod imp {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::path::PathBuf;
    use std::time::Duration;

    use crate::config::config_path;

    const SHOW_MSG: &[u8] = b"goto:show\n";
    const ACK_MSG: &[u8] = b"goto:ok\n";

    pub struct InstanceGuard {
        listener: TcpListener,
        path: PathBuf,
    }

    fn port_path() -> PathBuf {
        config_path().with_file_name("goto.port")
    }

    /// Si ya hay otra instancia corriendo, le pide que se muestre y devuelve `None`.
    /// Si no, abre un puerto local y guarda el número en `goto.port`.
    pub fn acquire_or_signal() -> Option<InstanceGuard> {
        let path = port_path();

        if let Some(port) = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| s.trim().parse::<u16>().ok())
        {
            let addr = SocketAddr::from(([127, 0, 0, 1], port));
            if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(150)) {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(150)));
                let _ = stream.set_write_timeout(Some(Duration::from_millis(150)));
                if stream.write_all(SHOW_MSG).is_ok() {
                    let mut buf = [0u8; 16];
                    if let Ok(n) = stream.read(&mut buf) {
                        if buf[..n].starts_with(ACK_MSG) {
                            return None;
                        }
                    }
                }
            }
        }

        // Puerto huérfano (tras un crash) o inexistente.
        let _ = std::fs::remove_file(&path);
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let listener = TcpListener::bind("127.0.0.1:0").ok()?;
        let port = listener.local_addr().ok()?.port();
        let _ = listener.set_nonblocking(true);
        let _ = std::fs::write(&path, port.to_string());

        Some(InstanceGuard { listener, path })
    }

    impl InstanceGuard {
        /// Devuelve `true` si otra instancia pidió mostrar esta ventana.
        pub fn poll_show(&self) -> bool {
            let mut should_show = false;
            while let Ok((mut stream, _addr)) = self.listener.accept() {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));
                let _ = stream.set_write_timeout(Some(Duration::from_millis(50)));
                let mut buf = [0u8; 16];
                if let Ok(n) = stream.read(&mut buf) {
                    if buf[..n].starts_with(SHOW_MSG) {
                        let _ = stream.write_all(ACK_MSG);
                        should_show = true;
                    }
                }
            }
            should_show
        }
    }

    impl Drop for InstanceGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

pub use imp::{acquire_or_signal, InstanceGuard};
