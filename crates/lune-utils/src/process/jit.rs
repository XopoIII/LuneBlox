/**
    Whether the Luau JIT is enabled for the current process.
*/
#[derive(Debug, Clone, Copy, Default)]
pub struct ProcessJitEnablement {
    enabled: bool,
}

impl ProcessJitEnablement {
    /// Creates a JIT enablement value.
    #[must_use]
    pub fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    /// Updates whether the JIT is enabled.
    pub fn set_status(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Returns whether the JIT is enabled.
    #[must_use]
    pub fn enabled(self) -> bool {
        self.enabled
    }
}

impl From<ProcessJitEnablement> for bool {
    fn from(val: ProcessJitEnablement) -> Self {
        val.enabled()
    }
}

impl From<bool> for ProcessJitEnablement {
    fn from(val: bool) -> Self {
        Self::new(val)
    }
}
