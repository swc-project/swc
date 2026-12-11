---
swc_core: patch
---

fix(node): Let `SWC_NATIVE_BINDING_CACHE_SKIP_SECURITY_CHECK=1` also skip the `0700` mode check on the native cache namespace directories, so the addon loads from filesystems that report every directory as `0777`.
