# Top Frame landing page

A single-file landing page (`index.html`, inline CSS, a tiny copy-button script) plus its assets.
No build step, no framework.

## Put it online in under a minute (Netlify Drop)

1. Open https://app.netlify.com/drop
2. Drag the whole **`site/`** folder onto the page.
3. You get a public URL immediately (you can rename it / add a custom domain in Netlify).

That is the fastest route and needs no account to start.

## Other hosts

- **Cloudflare Pages**: create a project, set the build output directory to `site`, no build command.
- **Vercel**: import the repo, set the output directory to `site`.
- **GitHub Pages**: in Settings › Pages, choose "Deploy from a branch", branch `main`, folder `/docs`.
  For that, copy `site/index.html` and `site/assets/` into `docs/` (they sit next to the markdown
  docs) and the page appears at `https://OLLAMA123.github.io/top-frame/`.
- **Any static host**: upload the contents of `site/`.

## Editing

- The **Download** button already points at `releases/latest`, so it never goes stale.
- Copy (headlines, features, FAQ) is plain HTML in `index.html`; search for the text and change it.
- Replace `assets/demo.gif` with a shorter, punchier before/after clip when you have one. Keep it
  under 5 MB.
- `assets/social.png` is the link-preview image (1200x630 is ideal).

## Notes

- The install section leads with Homebrew and the script because both clear the macOS quarantine, so
  visitors never hit the "damaged" dialog.
- Keep one call to action above the fold (Download). Everything else is secondary.