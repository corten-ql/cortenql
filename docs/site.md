# The documentation site

The site at `https://cortenql.dev` is made from `site/` and from Markdown in the rest of the repository. GitHub Pages serves it from the branch `gh-pages`, which has only the built files.

## Build it

Needs Cargo, Python 3.11 or newer and mdBook 0.5 (`cargo install mdbook --locked`).

```sh
bash tools/build-site.sh
python3 -m http.server --directory site/book 8000
```

Then open `http://localhost:8000`. The first command tests the code of the pages, builds them and the API reference into `site/book`, and checks the links. While you write, `mdbook serve site` shows the pages again after each change, without the API reference.

## Where the texts are

| Part | Source |
| --- | --- |
| Concepts and the other pages | `site/src` |
| Getting started, architecture, contributing, changelog and other documents | their own files: `{{#document docs/architecture.md}}` puts one into a page, and `#Heading` after the path only one section |
| Code, requests and responses | `site/snippets`, a crate that the tests of the workspace run |
| Generated numbers of the conformance tests | `conformance/suite/README.md` |
| The looks: colours, the bar at the top, the sidebar, the first page | `site/theme/site.css` and `site/theme/site.js`, on top of the default theme of mdBook. The icon is a copy of `assets/logo/ql-app-icon.svg` |
| The looks of the API reference | `site/theme/rustdoc.css` and `site/theme/rustdoc-header.html`, which `tools/build-site.sh` gives to rustdoc |

`site/documents.py` describes these tags and the links `repo:` and `api:`. A page has no code of its own, and `site/check.py` fails if one has. If a response changes, `UPDATE_RESPONSES=1 cargo test -p docs_snippets` writes the files in `site/snippets/requests` again.

## Publish it

```sh
bash tools/publish-site.sh --dry-run
bash tools/publish-site.sh
```

The script commits `site/book` with a `CNAME` file and `.nojekyll` to a new `gh-pages` branch and replaces the one on GitHub. The second command asks before it pushes.

**The site is public, also while the repository is private.** It has the documents, the whole public API and links to files of the repository. Until the repository is public, readers get a 404 for those links.

## Set it up once

These steps need the rights of the owner of the organization and of the domains.

### Check these two things first

1. **Is Pages available for a private repository on the plan of the organization?** It depends on the plan. If it is not, *Settings → Pages* of the repository says so. Then the repository has to be public, the plan has to change, or the built site goes into a public repository of its own.
2. **Does a site deploy from a branch while Actions is disabled?** Do not count on it. [GitHub's documentation](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site) says that a Pages site is always deployed with an Actions run, also when it is published from a branch. Publish once and see whether the site appears. If it does not, enable Actions for the repository. To keep the workflows of this repository from using minutes, disable them one by one on the *Actions* tab. Whether the deployment itself uses minutes of the plan is also worth checking.

If either answer is no, `site/book` is a directory of plain files that any static host can serve.

### Steps

1. **Verify the domains for the organization**, before anything points to GitHub, so that nobody else can claim them there. In the settings of the organization, under *Pages*, choose *Add a domain*, enter `cortenql.dev`, and create the `TXT` record that GitHub shows, with a name like `_github-pages-challenge-corten-ql.cortenql.dev`. Keep the record. Do the same for `cortenql.com` if it will ever point to GitHub.
2. **Publish the branch** with `tools/publish-site.sh`.
3. **Enable Pages.** In the repository, *Settings → Pages*, set *Source* to *Deploy from a branch* and choose `gh-pages` and `/ (root)`.
4. **Set the domain.** On the same page, *Custom domain* should show `cortenql.dev`, from the `CNAME` file. Enter it if it does not.
5. **Create the DNS records** of `cortenql.dev`, and remove other `A`, `AAAA` and wildcard records:

   | Type | Name | Value |
   | --- | --- | --- |
   | `A` | `@` | `185.199.108.153`, `185.199.109.153`, `185.199.110.153`, `185.199.111.153` |
   | `AAAA` | `@` | `2606:50c0:8000::153`, `2606:50c0:8001::153`, `2606:50c0:8002::153`, `2606:50c0:8003::153` |
   | `CNAME` | `www` | `corten-ql.github.io` |

   Compare the addresses with [GitHub's page](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site), since they can change. `dig cortenql.dev +noall +answer -t A` shows what the world sees.
6. **Enforce HTTPS** on the same settings page. The box can be checked once GitHub has a certificate, which can take some time after the DNS change. Browsers only open `.dev` domains with HTTPS, so nobody can read the site before that.
7. **Redirect `cortenql.com`.** A Pages site has one domain, so the redirect is made by the registrar or DNS provider: a permanent (301) redirect of `cortenql.com` and `www.cortenql.com` to `https://cortenql.dev`, with the path kept if that is offered. Check that it also works for `https://cortenql.com`, for which the provider needs a certificate.

Afterwards, publishing a change is `build-site.sh` and `publish-site.sh` again.
