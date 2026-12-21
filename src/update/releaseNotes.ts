// A release's notes (the GitHub release body, markdown) as plain blocks for the update
// dialog: section headings, bullet points and paragraphs, with **bold** and `code` inside.
// Never rendered as HTML. The release title and the "Verify your download" section are
// left out: the first repeats the version, the second is for people downloading by hand.

export type Inline = { text: string; bold?: boolean; code?: boolean };

export type Block = { kind: "heading"; text: string } | { kind: "item" | "text"; parts: Inline[] };

const SKIPPED_SECTION = /^verify your download$/i;

/** `**bold**` and `` `code` `` within a line; anything else is plain text */
export function parseInline(line: string): Inline[] {
  const parts: Inline[] = [];
  const pattern = /\*\*(.+?)\*\*|`([^`]+)`/g;
  let last = 0;
  for (const match of line.matchAll(pattern)) {
    if (match.index > last) parts.push({ text: line.slice(last, match.index) });
    if (match[1] !== undefined) parts.push({ text: match[1], bold: true });
    else parts.push({ text: match[2], code: true });
    last = match.index + match[0].length;
  }
  if (last < line.length) parts.push({ text: line.slice(last) });
  return parts;
}

export function parseNotes(body: string | undefined): Block[] {
  const blocks: Block[] = [];
  let skipping = false;
  for (const raw of (body ?? "").split(/\r?\n/)) {
    const line = raw.trim();
    if (!line) continue;
    // "# flipfile v0.17.0": the dialog already shows the version
    if (/^#\s/.test(line)) continue;
    const heading = /^#{2,6}\s+(.*)$/.exec(line);
    if (heading) {
      skipping = SKIPPED_SECTION.test(heading[1]);
      if (!skipping) blocks.push({ kind: "heading", text: heading[1] });
      continue;
    }
    if (skipping) continue;
    const item = /^[-*]\s+(.*)$/.exec(line);
    blocks.push(item ? { kind: "item", parts: parseInline(item[1]) } : { kind: "text", parts: parseInline(line) });
  }
  return blocks;
}

/** "12.4 MB" */
export const megabytes = (bytes: number) => `${(bytes / 1_000_000).toFixed(1)} MB`;
