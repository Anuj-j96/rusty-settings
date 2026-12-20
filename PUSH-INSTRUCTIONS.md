# Push Rusty Settings to GitHub

You push it yourself — no remote is configured and no credentials are in
this repo. Commits are already authored as **Anuj-j19**.

## First push (v1.0.0)

1. On GitHub (signed in as Anuj-j19), create a new **empty** repository,
   e.g. `rusty-settings`. Do not add a README/.gitignore/license there.
2. Extract `rusty-settings-v1.zip` somewhere on your PC.
3. Inside the extracted `settings-rust` folder, run:

```bat
git remote add origin https://github.com/Anuj-j19/rusty-settings.git
git push -u origin main
git tag -a v1.0.0 -m "Rusty Settings v1.0.0"
git push origin v1.0.0
```

## v1.1.0 update

The extracted `rusty-settings-v1.1.zip` folder is the **same repo**,
fast-forwarded: its `.git` history contains v1.0.0 plus the v1.1.0
commit(s) on `main`. Extract it, then inside its `settings-rust` folder:

```bat
git remote add origin https://github.com/Anuj-j19/rusty-settings.git
git push origin main
git tag -a v1.1.0 -m "Rusty Settings v1.1.0"
git push origin v1.1.0
```

(If you already added `origin` in that folder, skip the first line.
The push fast-forwards `main` — no force push needed, and the v1.0.0
tag stays pointing at the original release.)

That's it — the zips include the `.git` history, so all commits push
with their original authorship.
