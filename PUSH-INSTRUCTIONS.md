# Push Rusty Settings to GitHub - one version at a time

Repo: https://github.com/Anuj-j96/rusty-settings (you push; no credentials
in this repo; commits authored Anuj-j19).

Already on GitHub: v1.0.0, v1.1.0, v1.1.1. Do NOT move those tags.

## ⚠️ WARNING: `main` = v3.0.0 code. Do NOT push main yet.

Push ONLY one tag at a time, test it, fix bugs in a patch, then next.
Sequence: v1.1.1 (done) -> v1.2.0 -> v1.3.0 -> v2.0.0 -> v2.0.1 ->
v3.0.0 -> main last.

Next push:

```bat
git remote add origin https://github.com/Anuj-j96/rusty-settings.git
git push origin v1.2.0
git checkout v1.2.0
build.bat
```

Then, one by one (push tag -> checkout -> build -> test -> fix):

```bat
git push origin v1.3.0
git push origin v2.0.0
git push origin v2.0.1
git push origin v3.0.0
git push origin main
```

Test notes:
- v2.0.1: Home quick-setup overlap gone at any window width?
  Appearance -> HyperGlass blur/opacity sliders change the look live?
- v3.0.0: sidebar shows 263 total / new categories; ADMIN rows badged
  and refuse with a clear message; search finds new settings.
- First GPUI build downloads hundreds of crates, needs several GB
  free - build off C: (e.g. on E:). GPUI RAM unmeasured, far above
  the GDI 1.9 MB; RAM optimization is a later version.

Branch `gdi-v10-line` (old complete GDI app) is local backup/reference -
push it only if you want it public: `git push origin gdi-v10-line`.
