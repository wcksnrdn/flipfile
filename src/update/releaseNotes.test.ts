import { describe, expect, it } from "vitest";
import { megabytes, parseInline, parseNotes } from "./releaseNotes";

const BODY = `# flipfile v0.17.0

This release adds 27 file types.

### Images
- **SVG** works as input now.
- Also read: macOS icons (.icns).

### Verify your download
- Checksums: \`SHA256SUMS.txt\` lists every file.

### Fixed
- Numbers stay numbers, like \`9.50\`.`;

describe("parseNotes", () => {
  it("keeps headings, items and paragraphs, without the title or the download checks", () => {
    expect(parseNotes(BODY)).toEqual([
      { kind: "text", parts: [{ text: "This release adds 27 file types." }] },
      { kind: "heading", text: "Images" },
      { kind: "item", parts: [{ text: "SVG", bold: true }, { text: " works as input now." }] },
      { kind: "item", parts: [{ text: "Also read: macOS icons (.icns)." }] },
      { kind: "heading", text: "Fixed" },
      { kind: "item", parts: [{ text: "Numbers stay numbers, like " }, { text: "9.50", code: true }, { text: "." }] },
    ]);
  });

  it("joins a point wrapped over lines, as CHANGELOG.md writes them", () => {
    const changelog = `### Added

- **Ring size** in the Ring Workshop: the circle from 80 to
  200%, as the slider moves.
- Short one.
  Same point.

A paragraph that
  goes on.`;
    expect(parseNotes(changelog)).toEqual([
      { kind: "heading", text: "Added" },
      {
        kind: "item",
        parts: [{ text: "Ring size", bold: true }, { text: " in the Ring Workshop: the circle from 80 to 200%, as the slider moves." }],
      },
      { kind: "item", parts: [{ text: "Short one. Same point." }] },
      { kind: "text", parts: [{ text: "A paragraph that goes on." }] },
    ]);
  });

  it("has nothing to show for an empty body", () => {
    expect(parseNotes(undefined)).toEqual([]);
    expect(parseNotes("  \n\n")).toEqual([]);
  });
});

describe("parseInline", () => {
  it("leaves unmatched markers as text", () => {
    expect(parseInline("a ** b")).toEqual([{ text: "a ** b" }]);
    expect(parseInline("<b>not html</b>")).toEqual([{ text: "<b>not html</b>" }]);
  });
});

describe("megabytes", () => {
  it("rounds to one decimal", () => {
    expect(megabytes(12_400_000)).toBe("12.4 MB");
    expect(megabytes(0)).toBe("0.0 MB");
  });
});
