# Push Rusty Settings to GitHub — one version at a time

Repo: https://github.com/Anuj-j96/rusty-settings (you push; no credentials
in this repo; commits authored Anuj-j19).

## Sequence (push -> test on Windows -> fix patch -> next)

```bat
git remote add origin https://github.com/Anuj-j96/rusty-settings.git
git push origin v1.1.0
git push origin v1.2.0
git push origin v1.3.0
git push origin v2.0.0
git push origin main
```

Do NOT push all at once: push one tag, `git checkout <tag>`, `build.bat`,
test, report bugs (fixed as e.g. v2.0.1), then push the next.
Note: first GPUI build downloads hundreds of crates and takes minutes;
build on a drive with several GB free.

Branch `gdi-v10-line` (old complete GDI app) is local backup/reference —
push it only if you want it public: `git push origin gdi-v10-line`.
