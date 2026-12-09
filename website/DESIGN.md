---
name: PlumCrate website
description: A bilingual product site that takes its colors from the Sims-inspired PlumCrate desktop app.
colors:
  ink: "#122343"
  muted: "#435674"
  ground: "#f4f7fc"
  surface: "#ffffff"
  line: "#d8e2f1"
  blue: "#164fbd"
  cobalt: "#1646b6"
  stage: "#102b77"
  stage-text: "#e3ecff"
  lime: "#c8fa75"
  green: "#e8f8d1"
  green-ink: "#244a16"
  lime-ink: "#152c12"
  focus: "#286318"
typography:
  display:
    fontFamily: "Manrope, sans-serif"
    fontSize: "clamp(2.45rem, 5.6vw, 5rem)"
    fontWeight: 700
  headline:
    fontSize: "clamp(1.95rem, 3.8vw, 3.1rem)"
  subheading:
    fontSize: "clamp(1.25rem, 2.7vw, 2rem)"
  body:
    fontSize: "16px"
    lineHeight: 1.6
  navigation:
    fontSize: "14px"
  label:
    fontSize: "13px"
rounded:
  control: "8px"
  guide-link: "6px"
  guide-contents: "12px"
  app-frame: "14px"
  pill: "999px"
---

# PlumCrate website

The homepage leads with organizing Sims 4 mods and custom content. PlumCrate remains in the navigation wordmark, and the download label identifies the AppImage. The version and supported architecture sit below the download, beside a link to the alpha.5 release notes.

The hero uses the desktop app's cobalt and lime against a white reading surface. The introductory heading and download sit above a wide product screenshot. On phones the library gets its own crop so the mod art and switches remain visible. Selecting Settings reveals the full settings window. Selecting the current screenshot opens the complete capture. Screenshot tabs and the caption follow the image. Preserve attribution and mark demo artwork and synthetic app data clearly.

After the hero, alternate a short explanation with a crop of the corresponding workflow. Mod artwork and game folders belong in the screenshots, so avoid decorating these rows with stock images or invented UI. The setup sequence and closing download sit on a light surface. Desktop header, hero and closing downloads share the same resolved AppImage URL and retain a GitHub releases fallback.

The guide shares the same sticky header, language control and Manrope font. A contents disclosure starts closed on phones, opens by default on desktop when JavaScript is available, and highlights the current section without rewriting the URL. All links are present in the static HTML. The page heading follows the compact disclosure on phones.

`public/style.css` owns the shared palette, layout and header. `public/guide.css` owns the guide reading layout. Keep screenshots framed at 14px, reserve pills for interactive controls, and retain the desktop app's original plumbob.
