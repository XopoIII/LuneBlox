use std::sync::LazyLock;

use console::Style;

pub(super) static COLOR_GREEN: LazyLock<Style> = LazyLock::new(|| Style::new().green());
pub(super) static COLOR_YELLOW: LazyLock<Style> = LazyLock::new(|| Style::new().yellow());
pub(super) static COLOR_MAGENTA: LazyLock<Style> = LazyLock::new(|| Style::new().magenta());
pub(super) static COLOR_CYAN: LazyLock<Style> = LazyLock::new(|| Style::new().cyan());

pub(super) static STYLE_DIM: LazyLock<Style> = LazyLock::new(|| Style::new().dim());
