use swc_ecma_hooks::VisitMutHook;

use crate::{
    hook_utils::{HookBuilder, NoopHook},
    TraverseCtx,
};

pub(crate) mod explicit_resource_management;

#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Es2027Options {
    pub explicit_resource_management: bool,
}

impl Es2027Options {
    /// Returns true if any transform is enabled.
    pub fn is_enabled(&self) -> bool {
        self.explicit_resource_management
    }
}

pub fn hook(options: Es2027Options) -> impl VisitMutHook<TraverseCtx> {
    let hook = HookBuilder::new(NoopHook);

    let hook = hook.chain(if options.explicit_resource_management {
        Some(self::explicit_resource_management::hook())
    } else {
        None
    });

    hook.build()
}
