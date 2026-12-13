---
swc_core: patch
---

fix(node): Let `SWC_NATIVE_BINDING_CACHE_SKIP_SECURITY_CHECK=1` also skip the group/other write-bit check on native cache files, so the addon loads from filesystems that report every file as `0666`.
