use nom::{combinator::eof, Parser};

use crate::util::{ws, wsi};

#[test]
fn test_ws() {
    assert_eq!(ws(eof::<&str, ()>).parse("# a comment\n"), Ok(("", "")))
}

#[test]
fn test_wsi_backslash() {
    let input = r"   \
          ";
    assert_eq!(wsi(eof::<&str, ()>).parse(input), Ok(("", "")))
}

// https://github.com/zephyrproject-rtos/zephyr/blob/04d9fb10f443670eb3f261d683533b9cd5933ad0/drivers/bluetooth/hci/Kconfig.esp32#L766-L767
#[test]
#[cfg(feature = "kconfiglib")]
fn test_ws_comment_with_line_continuation() {
    let input = "# SOC_SERIES_ESP32C5 || \\\n\tSOC_SERIES_ESP32S31\n\n";
    assert_eq!(ws(eof::<&str, ()>).parse(input), Ok(("", "")))
}
