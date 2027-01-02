#[cfg(feature = "display")]
use crate::tristate::Tristate;

#[cfg(feature = "display")]
#[test]
fn test_tristate_to_string() {
    assert_eq!(Tristate::Yes.to_string(), "y");
    assert_eq!(Tristate::Module.to_string(), "m");
    assert_eq!(Tristate::No.to_string(), "n");
}
