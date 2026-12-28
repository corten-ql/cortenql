// What the pages of cortenql.dev have on top of mdBook: the brand in the sidebar, the tabs in the bar at the top,
// and the name of the part of the book above the title. `site.css` has the looks.
(function () {
  const root = typeof path_to_root === "string" ? path_to_root : "";
  // The mark of assets/logo/ql-mark-light.svg. The ties take the colour of the text, so it fits both themes.
  const mark =
    '<svg viewBox="0 0 200 200" aria-hidden="true">' +
    '<g class="cq-bar"><rect x="26" y="76" width="16" height="96"/><rect x="58" y="58" width="16" height="51"/>' +
    '<rect x="58" y="133" width="16" height="39"/><rect x="90" y="40" width="16" height="132"/>' +
    '<rect x="122" y="58" width="16" height="51"/><rect x="122" y="133" width="16" height="39"/>' +
    '<rect x="154" y="76" width="16" height="96"/></g>' +
    '<g class="cq-tie"><rect x="14" y="112" width="9" height="18"/><rect x="45" y="112" width="42" height="18"/>' +
    '<rect x="109" y="112" width="42" height="18"/><rect x="173" y="112" width="13" height="18"/></g></svg>';
  const tabs = [
    ["Getting started", "getting-started.html", ["getting-started.html"]],
    ["Documentation", "concepts/index.html", ["concepts/", "how-it-works.html", "when-to-use.html"]],
    ["Examples", "examples/index.html", ["examples/"]],
    ["API reference", "api-reference.html", ["api-reference.html"]],
    ["Project", "project/viaduct.html", ["project/", "internals/"]],
  ];

  function element(tag, className, html) {
    const node = document.createElement(tag);
    node.className = className;
    node.innerHTML = html;
    return node;
  }

  // The path of this page from the root of the site, like `concepts/schema.html`.
  function pagePath() {
    const here = new URL(document.baseURI);
    const top = new URL(root || "./", here);
    const path = here.pathname.slice(top.pathname.length);
    return path === "" ? "index.html" : path;
  }

  const sidebar = document.getElementById("mdbook-sidebar");
  if (sidebar && !sidebar.querySelector(".cq-brand")) {
    const brand = element("a", "cq-brand", mark + "<span>CortenQL</span><small>0.2 unstable</small>");
    brand.href = root + "index.html";
    sidebar.insertBefore(brand, sidebar.firstChild);
  }

  const bar = document.getElementById("mdbook-menu-bar");
  const title = bar && bar.querySelector(".menu-title");
  const right = bar && bar.querySelector(".right-buttons");
  if (title && right) {
    title.innerHTML = '<a href="' + root + 'index.html">' + mark + "CortenQL</a>";
    const path = pagePath();
    const nav = element("nav", "cq-tabs", "");
    nav.setAttribute("aria-label", "Parts of the documentation");
    for (const [label, href, prefixes] of tabs) {
      const link = element("a", "", label);
      link.href = root + href;
      if (prefixes.some((prefix) => path === prefix || (prefix.endsWith("/") && path.startsWith(prefix)))) {
        link.className = "cq-current";
        link.setAttribute("aria-current", "true");
      }
      nav.appendChild(link);
    }
    title.after(nav);
    // Search and the theme go to the right, beside the link to the repository.
    for (const id of ["mdbook-search-toggle", "mdbook-theme-toggle", "mdbook-theme-list"]) {
      const node = document.getElementById(id);
      if (node) right.insertBefore(node, right.firstChild);
    }
  }
  const coal = document.getElementById("mdbook-theme-coal");
  if (coal) coal.textContent = "Dark";

  // With room for it, the sidebar is always open, also if the reader closed it when that was possible. `site.css`
  // hides the button at the same width. In a smaller window it is closed until the reader opens it.
  const toggle = document.getElementById("mdbook-sidebar-toggle-anchor");
  const wide = window.matchMedia("(min-width: 1080px)");
  function openIfWide() {
    if (toggle && toggle.checked !== wide.matches) document.getElementById("mdbook-sidebar-toggle").click();
  }
  openIfWide();
  wide.addEventListener("change", openIfWide);

  // The links to the pages before and after have only an arrow. The sidebar knows the titles.
  for (const link of document.querySelectorAll(".mobile-nav-chapters")) {
    const chapter = sidebar && [...sidebar.querySelectorAll(".chapter a[href]")].find((it) => it.href === link.href);
    if (!chapter) continue;
    const title = element("span", "", "");
    title.textContent = chapter.textContent.trim();
    if (link.classList.contains("next")) link.prepend(title);
    else link.append(title);
  }

  // The label above the title: the heading of the sidebar that the open page is under.
  const heading = document.querySelector(".content main > h1:first-child");
  const active = sidebar && sidebar.querySelector("a.active");
  if (heading && active) {
    let item = active.closest("li.chapter-item");
    let part = null;
    while (item && !part) {
      part = item.matches("li.part-title") ? item : item.querySelector(":scope > li.part-title");
      item = item.previousElementSibling;
    }
    if (part) heading.before(element("p", "cq-eyebrow", part.textContent));
  }
})();
