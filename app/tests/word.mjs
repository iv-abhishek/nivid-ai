// A small Word file with comments of an officer, as somebody else would send it. All text is made up.
import { crc32 } from "node:zlib";

const TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml";
const OPEN = "http://schemas.openxmlformats.org";
const LINK = `${OPEN}/officeDocument/2006/relationships`;

/** A zip file without compression. */
function zip(parts) {
  const files = [];
  const list = [];
  let at = 0;
  for (const [name, text] of parts) {
    const [n, body] = [Buffer.from(name), Buffer.from(text)];
    const head = Buffer.alloc(26);
    head.writeUInt16LE(20, 0);
    head.writeUInt32LE(crc32(body), 10);
    head.writeUInt32LE(body.length, 14);
    head.writeUInt32LE(body.length, 18);
    head.writeUInt16LE(n.length, 22);
    const place = Buffer.alloc(14);
    place.writeUInt32LE(at, 10);
    const file = Buffer.concat([Buffer.from("PK\x03\x04"), head, n, body]);
    files.push(file);
    list.push(Buffer.concat([Buffer.from("PK\x01\x02\x14\x00"), head, place, n]));
    at += file.length;
  }
  const end = Buffer.alloc(18);
  const size = list.reduce((sum, l) => sum + l.length, 0);
  end.writeUInt16LE(list.length, 4);
  end.writeUInt16LE(list.length, 6);
  end.writeUInt32LE(size, 8);
  end.writeUInt32LE(at, 12);
  return Buffer.concat([...files, ...list, Buffer.from("PK\x05\x06"), end]);
}

export function word(text, comments) {
  const ns = `xmlns:w="${OPEN}/wordprocessingml/2006/main"`;
  const line = (inside) => `<w:p>${inside}</w:p>`;
  const run = (words) => `<w:r><w:t>${words}</w:t></w:r>`;
  const marked = comments.map((_, n) => line(`<w:commentRangeStart w:id="${n}"/>${run(`Line ${n}.`)}<w:commentRangeEnd w:id="${n}"/><w:r><w:commentReference w:id="${n}"/></w:r>`));
  const said = comments.map((c, n) => `<w:comment w:id="${n}" w:author="An Officer" w:initials="AO">${line(run(c))}</w:comment>`);
  const links = (all) => `<Relationships xmlns="${OPEN}/package/2006/relationships">${all}</Relationships>`;
  return zip([
    ["[Content_Types].xml", `<Types xmlns="${OPEN}/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="${TYPE}.document.main+xml"/><Override PartName="/word/comments.xml" ContentType="${TYPE}.comments+xml"/></Types>`],
    ["_rels/.rels", links(`<Relationship Id="r1" Type="${LINK}/officeDocument" Target="word/document.xml"/>`)],
    ["word/_rels/document.xml.rels", links(`<Relationship Id="r1" Type="${LINK}/comments" Target="comments.xml"/>`)],
    ["word/comments.xml", `<w:comments ${ns}>${said.join("")}</w:comments>`],
    ["word/document.xml", `<w:document ${ns}><w:body>${line(run(text))}${marked.join("")}</w:body></w:document>`],
  ]);
}
