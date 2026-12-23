use std::io::{stdout, Write};

pub fn beep(enabled: bool) {
    if enabled {
        let mut out = stdout();
        let _ = out.write_all(b"\x07");
        let _ = out.flush();
    }
}
