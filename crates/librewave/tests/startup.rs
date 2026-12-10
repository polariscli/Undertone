use std::process::Command;

#[test]
fn reports_a_missing_display_without_staying_open() {
    let output = Command::new("timeout")
        .args(["10", env!("CARGO_BIN_EXE_librewave")])
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env("LIBREWAVE_SOCKET", "")
        .output()
        .expect("run the desktop client without a display");

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("LibreWave requires a Wayland or X11 display"),
        "{output:?}"
    );
}
