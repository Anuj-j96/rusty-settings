# Push Rusty Settings to GitHub

You push it yourself — no remote is configured and no credentials are in
this repo. Commits are already authored as **Anuj-j19**.

1. On GitHub (signed in as Anuj-j19), create a new **empty** repository,
   e.g. `rusty-settings`. Do not add a README/.gitignore/license there.
2. Extract `rusty-settings-v1.zip` somewhere on your PC.
3. Inside the extracted `settings-rust` folder, run:

```bat
git remote add origin https://github.com/Anuj-j19/rusty-settings.git
git push -u origin main
```

That's it — the zip includes the `.git` history, so all commits push
with their original authorship.
