//! The reference Kconfig parsers of the docker image.

/// A parser of the image.
#[derive(Debug, Clone, Copy)]
pub struct Tool {
    pub name: &'static str,
    pub(crate) command: &'static [&'static str],
}

pub const TOOLS: [Tool; 4] = [
    Tool {
        name: "linux",
        command: &["/opt/linux/conf", "--alldefconfig"],
    },
    Tool {
        name: "uboot",
        command: &["/opt/uboot/conf", "--alldefconfig"],
    },
    Tool {
        name: "coreboot",
        command: &["/opt/coreboot/conf", "--alldefconfig"],
    },
    Tool {
        name: "zephyr",
        command: &["python3", "/opt/zephyr_conf.py"],
    },
];
