"""Equivalent of `conf --alldefconfig` with the kconfiglib of Zephyr."""

import sys

sys.path.insert(0, "/opt/zephyr/scripts/kconfig")

import kconfiglib  # noqa: E402

try:
    kconfiglib.Kconfig(sys.argv[1], suppress_traceback=False).write_config()
except (kconfiglib.KconfigError, OSError) as error:
    sys.exit(f"{type(error).__name__}: {error}")
