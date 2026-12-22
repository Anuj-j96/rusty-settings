# Push Rusty Settings to GitHub — one version at a time

Repo: https://github.com/Anuj-j96/rusty-settings (you push; no credentials
in this repo; commits authored Anuj-j19).

Already on GitHub: v1.0.0, v1.1.0. Do NOT move those tags.

## ⚠️ WARNING: `main` = v2.0.0 GPUI code. Do NOT push main yet.

Push ONLY one tag at a time, test it, fix bugs in a patch, then next:

```bat
git remote add origin https://github.com/Anuj-j96/rusty-settings.git
git push origin v1.1.1
```

Then test v1.1.1 first:

```bat
git checkout v1.1.1
build.bat
```

Check: animation smooth now? RAM still ~1.9 MB idle? Screenshot.
Bugs -> fixed as v1.1.2 before moving on.

Then, one by one (push tag -> checkout -> build -> test -> fix):

```bat
git push origin v1.2.0
git push origin v1.3.0
git push origin v2.0.0
git push origin main
```

Note: first GPUI (v2.0.0) build downloads hundreds of crates, takes
minutes and needs several GB free — build off C: (e.g. on E:).
GPUI RAM is unmeasured and will be far above the GDI 1.9 MB; UI clone
+ smooth animation came first, RAM optimization is a later version.

Branch `gdi-v10-line` (old complete GDI app) is local backup/reference —
push it only if you want it public: `git push origin gdi-v10-line`.
