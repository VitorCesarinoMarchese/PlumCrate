"""Keep the public README and current documentation navigable."""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[2]


class Documentation(unittest.TestCase):
    def test_current_documentation_links_resolve(self):
        pages = [ROOT / "README.md", *(ROOT / "docs").glob("*.md")]
        for page in pages:
            with self.subTest(page=page.relative_to(ROOT)):
                content = page.read_text()
                targets = re.findall(r"!?\[[^\]]*\]\(([^)]+)\)", content)
                targets += re.findall(r'<img\b[^>]*\bsrc="([^"]+)"', content)
                for target in targets:
                    if "://" in target or target.startswith("#"):
                        continue
                    path = target.split("#", 1)[0]
                    self.assertTrue((page.parent / path).exists(), f"{page}: missing {target}")

    def test_developer_guides_live_in_docs(self):
        for name in ["README.md", "development.md", "native-app.md", "native-design.md"]:
            self.assertTrue((ROOT / "docs" / name).is_file(), name)
        self.assertFalse((ROOT / "native/DESIGN.md").exists())
        readme = (ROOT / "README.md").read_text()
        self.assertNotIn("```bash", readme)
        self.assertNotIn("cargo test", readme)
        self.assertIn("docs/", readme)

    def test_docs_index_and_current_guides_stay_up_to_date(self):
        index = (ROOT / "docs/README.md").read_text()
        for guide in [
            "native-app.md",
            "development.md",
            "app-updates.md",
            "appimage.md",
            "browser-downloads.md",
            "mod-updates.md",
            "project-details.md",
            "native-management-design.md",
            "process-crash-verification.md",
            "native-design.md",
            "images/README.md",
        ]:
            self.assertIn(f"({guide})", index, f"docs/README.md should link {guide}")
        current = [
            ROOT / "README.md",
            ROOT / "DESIGN.md",
            ROOT / "docs/native-app.md",
            ROOT / "docs/development.md",
            ROOT / "docs/native-design.md",
            ROOT / "docs/native-management-design.md",
        ]
        stale = [
            "blue rail",
            "240-point rail",
            "240-point blue navigation rail",
            "navigation-library-light.png",
            ".impeccable/",
        ]
        for page in current:
            content = page.read_text()
            for phrase in stale:
                self.assertNotIn(phrase, content, f"{page.relative_to(ROOT)} still mentions {phrase!r}")
        readme = (ROOT / "README.md").read_text()
        for term in ["Collections", "Folders", "Discover", "Updates", "Trash"]:
            self.assertIn(term, readme, f"README.md should describe {term}")


if __name__ == "__main__":
    unittest.main()
