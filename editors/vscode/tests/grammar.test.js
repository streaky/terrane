'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const { before, after, test } = require('node:test');
const { Registry, INITIAL } = require('vscode-textmate');
const oniguruma = require('vscode-oniguruma');

let registry;
let grammar;
const fixtureDir = path.join(__dirname, 'fixtures/vscode-grammars');
before(async () => {
  const wasm = await fs.readFile(require.resolve('vscode-oniguruma/release/onig.wasm'));
  await oniguruma.loadWASM(wasm.buffer.slice(wasm.byteOffset, wasm.byteOffset + wasm.byteLength));
  const raw = JSON.parse(await fs.readFile(path.join(__dirname, '../syntaxes/terrane.tmLanguage.json'), 'utf8'));
  const fence = JSON.parse(await fs.readFile(path.join(__dirname, '../syntaxes/terrane-markdown.tmLanguage.json'), 'utf8'));
  const grammars = {
    'source.terrane': raw,
    'markdown.terrane.codeblock': fence,
    'text.html.markdown': JSON.parse(await fs.readFile(path.join(fixtureDir, 'markdown.tmLanguage.json'), 'utf8')),
    'source.rust': JSON.parse(await fs.readFile(path.join(fixtureDir, 'rust.tmLanguage.json'), 'utf8')),
  };
  registry = new Registry({
    onigLib: Promise.resolve({
      createOnigScanner: patterns => new oniguruma.OnigScanner(patterns),
      createOnigString: text => new oniguruma.OnigString(text),
    }),
    loadGrammar: async scope => grammars[scope] ?? null,
    getInjections: scope => ['source.terrane', 'text.html.markdown'].includes(scope)
      ? ['markdown.terrane.codeblock'] : [],
  });
  grammar = await registry.loadGrammar('source.terrane');
});
after(() => registry?.dispose());

function tokenize(text, language = grammar) {
  let state = INITIAL;
  return text.split('\n').map(line => {
    const result = language.tokenizeLine(line, state);
    state = result.ruleStack;
    return { line, tokens: result.tokens };
  });
}
function scopesAt(row, text) {
  const start = row.line.indexOf(text);
  assert(start >= 0, `Missing ${text}`);
  return row.tokens.find(token => token.startIndex <= start && token.endIndex > start).scopes;
}
const has = (row, text, scope) => assert(scopesAt(row, text).includes(scope), `${row.line}: ${text} must have ${scope}`);
const lacks = (row, text, scope) => assert(!scopesAt(row, text).includes(scope), `${row.line}: ${text} must not have ${scope}`);

test('joined identifier runs are not operators but postfix updates remain operators', () => {
  for (const name of ['copy--of', 'copy++able', 'a---b', 'a-++b', 'a++--b']) {
    const [row] = tokenize(name);
    assert(!row.tokens.some(token => token.scopes.includes('keyword.operator.terrane')), name);
  }
  for (const update of ['x++', 'count--', '(count)++']) {
    const [row] = tokenize(update);
    has(row, update.endsWith('++') ? '++' : '--', 'keyword.operator.terrane');
  }
});

test('contextual words retain identifier highlighting outside their syntactic roles', () => {
  for (const word of ['enum', 'owning', 'consuming', 'associated', 'global']) {
    const [row] = tokenize(`${word} = 3`);
    lacks(row, word, 'keyword.control.terrane');
  }
  for (const [text, word] of [['enum status', 'enum'], ['owning interface resource', 'owning'],
    ['consuming async function close;', 'consuming'], ['associated type Item', 'associated']]) {
    has(tokenize(text)[0], word, 'keyword.control.terrane');
  }
  for (const word of ['true', 'false', 'none']) has(tokenize(`value = ${word}`)[0], word, 'constant.language.terrane');
});

test('block text starts after complete expression prefixes and dedentation ends it', () => {
  for (const header of ['>>', 'value = >>', 'return >>', 'x = a + >>', "call; 'a', >>",
    "call; 'a/>b', >>", 'value = [ >>', 'value = { >>', 'value = /* note */ >>']) {
    const rows = tokenize(`${header}\n  rust\n    opaque = rust\nreturn none`);
    has(rows[1], 'rust', 'string.unquoted.block.terrane');
    has(rows[2], 'rust', 'string.unquoted.block.terrane');
    lacks(rows[1], 'rust', 'meta.rust-block.terrane');
    lacks(rows[3], 'return', 'string.unquoted.block.terrane');
  }
});

test('pipe and colon tokens do not introduce block-text bodies', () => {
  for (const prefix of ['|', ':', '::']) {
    const rows = tokenize(`value = a ${prefix} >>\n  body\nreturn none`);
    lacks(rows[1], 'body', 'string.unquoted.block.terrane');
    lacks(rows[1], 'body', 'meta.embedded.block.rust');
  }
});

test('tail text follows expression-start delimiters and operator tokens', () => {
  for (const line of ['>tail', '  >tail', 'return >tail', 'value = >tail',
    'value = a + >tail', 'value = a+ >tail', 'value = a == >tail',
    'call; >tail', "call; 'first', >tail", 'value = (>tail', 'value = [>tail',
    'value = {>tail', 'value = a + /* note */ >tail', 'return/* note */>tail']) {
    const rows = tokenize(`${line}\nreturn none`);
    has(rows[0], '>tail', 'string.unquoted.tail.terrane');
    lacks(rows[1], 'return', 'string.unquoted.tail.terrane');
  }
});

test('tail text does not start after pipe/colon or inside opaque text and identifiers', () => {
  for (const line of ['value = a | >tail', 'value = a : >tail', 'value = a :: >tail',
    'value = a+>tail', '# value = a + >tail', '// value = a + >tail',
    "value = 'a + >tail'", '/* value = a + >tail */']) {
    lacks(tokenize(line)[0], '>tail', 'string.unquoted.tail.terrane');
  }
});

test('tail text may immediately follow a distinct operator token', () => {
  for (const line of ['value = a +>tail', 'value = 3 +>tail', 'value = 3+>tail',
    'value = 3.5+>tail', 'value = 0xff+>tail', "value = 'b' <>tail",
    "value = 'b' ->tail", 'value = a!>tail', 'value = a&>tail',
    'value = a <<>tail', 'value = a >=>tail', 'value = a >> >tail']) {
    const rows = tokenize(`${line}\nreturn none`);
    has(rows[0], '>tail', 'string.unquoted.tail.terrane');
    lacks(rows[1], 'return', 'string.unquoted.tail.terrane');
  }
});

test('adjacency cannot split joined names, update tokens or shift operands into text', () => {
  for (const line of ['value = a+>tail', 'value = a+++>tail', 'value = a-++>tail',
    'value = a<<>tail', 'value = 3++>tail', 'value = a ++>tail', 'value = 3-->tail',
    'value = a -->tail', 'value = a >>tail', 'value = a >tail']) {
    lacks(tokenize(line)[0], '>tail', 'string.unquoted.tail.terrane');
  }
});

test('many inline comments retain native headers and ordinary expression scopes', () => {
  const comments = '/* note ** still comment */ '.repeat(60);
  const rows = tokenize(`value int = ${comments}rust\n  42\nreturn none`);
  has(rows[0], 'rust', 'meta.rust-block.terrane');
  has(rows[1], '42', 'meta.embedded.block.rust');
  lacks(rows[2], 'return', 'meta.embedded.block.rust');
  const ordinary = tokenize(`value = ${comments}false\n  body`);
  has(ordinary[0], 'false', 'constant.language.terrane');
  lacks(ordinary[1], 'body', 'meta.embedded.block.rust');
  const text = tokenize(`value = ${comments}>>\n  text body\nreturn none`);
  has(text[1], 'text', 'string.unquoted.block.terrane');
});

test('quoted arguments are preserved in block-text and Rust initializer headers', () => {
  has(tokenize("call; 'first', >>\n  body")[0], 'first', 'string.quoted.single.terrane');
  const rows = tokenize("@[option; '--value'] value string = rust /* note */\n  String::new()\nreturn none");
  has(rows[0], '--value', 'string.quoted.single.terrane');
  has(rows[0], 'rust', 'keyword.control.terrane');
  has(rows[0], 'note', 'comment.block.terrane');
  has(rows[1], 'String', 'meta.embedded.block.rust');
  lacks(rows[2], 'return', 'meta.embedded.block.rust');
});

test('double strings tokenize code interpolation, nested quotes, calls, selectors and brace escapes', () => {
  const row = tokenize(`value = "hello {{literal}} {render(user.name, "inner {count}")}"`)[0];
  has(row, 'hello', 'string.quoted.double.terrane');
  has(row, '{{', 'constant.character.escape.terrane');
  has(row, 'render', 'meta.interpolation.terrane');
  has(row, 'user', 'meta.interpolation.terrane');
  has(row, 'name', 'meta.interpolation.terrane');
  has(row, 'inner', 'string.quoted.double.terrane');
  has(row, 'count', 'meta.interpolation.terrane');
});
test('interpolation selector marker and key have separate scopes', () => {
  const row = tokenize('value = "x {(render; user) !: plain}"')[0];
  has(row, '!: ', 'keyword.operator.terrane');
  has(row, 'plain', 'variable.other.interpolation-key.terrane');
  lacks(tokenize('value = "x {!: plain}"')[0], 'plain', 'variable.other.interpolation-key.terrane');
});

test('raw single strings only escape quote and backslash', () => {
  const row = tokenize(String.raw`value = 'raw \n \' \\ \q'`)[0];
  has(row, String.raw`\n`, 'string.quoted.single.terrane');
  lacks(row, String.raw`\n`, 'constant.character.escape.terrane');
  has(row, String.raw`\'`, 'constant.character.escape.terrane');
  has(row, String.raw`\\`, 'constant.character.escape.terrane');
  lacks(row, String.raw`\q`, 'constant.character.escape.terrane');
});

test('double escapes, interpolation-adjacent braces, and malformed boundaries recover', () => {
  const row = tokenize(String.raw`value = "\n \q \" {item}}} {{tail}}"`)[0];
  has(row, String.raw`\n`, 'constant.character.escape.terrane');
  lacks(row, String.raw`\q`, 'constant.character.escape.terrane');
  has(row, String.raw`\q`, 'invalid.illegal.escape.terrane');
  has(row, String.raw`\"`, 'constant.character.escape.terrane');
  has(row, '{item}', 'meta.interpolation.terrane');
  has(row, '{{tail}}', 'string.quoted.double.terrane');
  const close = row.line.indexOf('}}}');
  const scopesAtOffset = offset => row.tokens.find(token => token.startIndex <= offset && token.endIndex > offset).scopes;
  assert(scopesAtOffset(close).includes('punctuation.section.interpolation.end.terrane'));
  assert(scopesAtOffset(close + 1).includes('constant.character.escape.terrane'));
  assert(!scopesAtOffset(close + 1).includes('meta.interpolation.terrane'));
  const evenBackslashes = tokenize(String.raw`value = "slash\\" + outside`)[0];
  has(evenBackslashes, '+', 'keyword.operator.terrane');
  lacks(evenBackslashes, 'outside', 'string.quoted.double.terrane');
  const oddBackslashes = tokenize(String.raw`value = "slash\" still string" + outside`)[0];
  has(oddBackslashes, 'still string', 'string.quoted.double.terrane');
  has(oddBackslashes, '+', 'keyword.operator.terrane');
  const malformed = tokenize('value = "{call("inner")}"')[0];
  has(malformed, 'inner', 'string.quoted.double.terrane');
  const following = tokenize('value = "{unfinished\nreturn none');
  lacks(following[1], 'return', 'meta.interpolation.terrane');
});

test('byte escapes and unicode escapes stay inside string scopes', () => {
  const row = tokenize(String.raw`value = b'\n\r\t\0\xAF'`)[0];
  for (const escape of [String.raw`\n`, String.raw`\r`, String.raw`\t`, String.raw`\0`, String.raw`\xAF`]) {
    has(row, escape, 'constant.character.escape.terrane');
  }
  const unicode = tokenize(String.raw`value = "\u{1F600}"`)[0];
  has(unicode, String.raw`\u{1F600}`, 'constant.character.escape.terrane');
  lacks(unicode, '{1F600}', 'meta.interpolation.terrane');
});

test('unknown double escapes and unmatched closing braces are invalid, not raw text', () => {
  const double = tokenize(String.raw`value = "\q \x41 lone} {{literal}} {item}"`)[0];
  has(double, String.raw`\q`, 'invalid.illegal.escape.terrane');
  has(double, String.raw`\x`, 'invalid.illegal.escape.terrane');
  has(double, '}', 'invalid.illegal.brace.terrane');
  lacks(double, '{{', 'invalid.illegal.brace.terrane');
  has(double, '{item}', 'meta.interpolation.terrane');
  const raw = tokenize(String.raw`value = '\q \x41 }'`)[0];
  lacks(raw, String.raw`\q`, 'invalid.illegal.escape.terrane');
  lacks(raw, '}', 'invalid.illegal.brace.terrane');
});
test('interpolation key marker is not scoped in ordinary code', () => {
  lacks(tokenize('value = user !: plain')[0], '!: ', 'variable.other.interpolation-key.terrane');
});


test('unfinished Terrane text ends at the physical line boundary', () => {
  const rows = tokenize("value = 'unfinished\nrust\n  42\nreturn none");
  has(rows[0], 'unfinished', 'string.quoted.single.terrane');
  lacks(rows[1], 'rust', 'string.quoted.single.terrane');
  has(rows[1], 'rust', 'meta.rust-block.terrane');
  has(rows[2], '42', 'meta.embedded.block.rust');
});

test('comments and tail text cannot introduce block text or native regions', () => {
  for (const header of ['# value = >>', '// value = >>', '> value = >>', 'return >value = >>',
    'value = >text = >>', '# value = rust', '// value = rust', '> value = rust', 'value = >text = rust',
    '  >value = rust', '  return >value = >>', '  >value = >>']) {
    const rows = tokenize(`${header}\n    body`);
    lacks(rows[1], 'body', 'string.unquoted.block.terrane');
    lacks(rows[1], 'body', 'meta.embedded.block.rust');
  }
});

test('documentation owns its full line and multiline body, not following Terrane', () => {
  const rows = tokenize([
    '@[doc; a [bracket] and value = rust]  ',
    'function first;',
    '    @[doc;',
    '',
    '        ]',
    '        ```trn',
    '        function example;',
    '            /* unfinished comment',
    '        ````',
    '        value = rust',
    '    ]',
    '    return none',
  ].join('\n'));
  has(rows[0], '[bracket]', 'meta.embedded.inline.terrane-doc');
  lacks(rows[0], 'rust', 'meta.rust-block.terrane');
  lacks(rows[1], 'function', 'meta.documentation.terrane');
  has(rows[4], ']', 'meta.embedded.block.terrane-doc');
  has(rows[6], 'function', 'meta.embedded.block.terrane');
  has(rows[6], 'function', 'keyword.control.terrane');
  has(rows[8], '````', 'punctuation.definition.markdown');
  lacks(rows[9], 'rust', 'meta.rust-block.terrane');
  lacks(rows[10], ']', 'meta.documentation.terrane');
  has(rows[11], 'return', 'keyword.control.terrane');
});

test('legacy comment delimiters are ordinary comments, not Markdown', () => {
  const rows = tokenize('/// **plain**\n/** *plain* */\nfunction next;');
  has(rows[0], '**plain**', 'comment.line.double-slash.terrane');
  has(rows[1], '*plain*', 'comment.block.terrane');
  for (const row of rows) assert(!row.tokens.some(token => token.scopes.includes('text.html.markdown')));
});

test('pinned VS Code grammars handle Markdown and recursively nested fences', async () => {
  const rows = tokenize([
    '@[doc; **warning** [link](https://example.com) and `value[0]`]',
    '@[doc;',
    '    # Heading',
    '    - *list*',
    '',
    '    ````terrane',
    '    @[doc;',
    '        ```rust',
    '        let value = 42;',
    '        ```',
    '    ]',
    '    function example;',
    '    `````',
    '    rust',
    '    **back in Markdown**',
    ']',
    'function subject;',
  ].join('\n'));
  has(rows[0], 'warning', 'markup.bold.markdown');
  has(rows[0], 'https://example.com', 'markup.underline.link.markdown');
  has(rows[0], 'value[0]', 'markup.inline.raw.string.markdown');
  has(rows[2], 'Heading', 'markup.heading.markdown');
  has(rows[3], 'list', 'markup.italic.markdown');
  has(rows[8], 'let', 'keyword.other.rust');
  has(rows[8], 'let', 'meta.embedded.block.terrane');
  has(rows[11], 'function', 'keyword.control.terrane');
  lacks(rows[11], 'function', 'meta.embedded.block.rust');
  lacks(rows[13], 'rust', 'meta.rust-block.terrane');
  lacks(rows[13], 'rust', 'meta.embedded.block.rust');
  has(rows[14], 'back in Markdown', 'markup.bold.markdown');
  lacks(rows[16], 'function', 'text.html.markdown');

  const markdown = await registry.loadGrammar('text.html.markdown');
  for (const language of [undefined, markdown]) {
    const quote = ['> ~~~trn', '> function nested;', '> ~~~', '> **after**'];
    const input = language ? quote : ['@[doc;', ...quote.map(line => `    ${line}`), ']'];
    const rows = tokenize(input.join('\n'), language);
    const start = language ? 0 : 1;
    has(rows[start + 1], 'function', 'markup.quote.markdown');
    has(rows[start + 1], 'function', 'meta.embedded.block.terrane');
    has(rows[start + 3], 'after', 'markup.bold.markdown');
    lacks(rows[start + 3], 'after', 'meta.embedded.block.terrane');
  }
});

test('tab-indented documentation strips its structural prefix before tokenizing Markdown', () => {
  const rows = tokenize([
    '@[doc;',
    '\t# Tab heading',
    '    **Space body**',
    '\t]',
    '\t*still in Markdown*',
    ']',
    '\t@[doc;',
    '\t\t~~~trn',
    '\t\tfunction example;',
    '\t\t~~~',
    '\t    ]',
    '\tfunction subject;',
  ].join('\n'));
  has(rows[1], 'Tab heading', 'markup.heading.markdown');
  has(rows[2], 'Space body', 'markup.bold.markdown');
  has(rows[3], ']', 'meta.embedded.block.terrane-doc');
  has(rows[4], 'still in Markdown', 'markup.italic.markdown');
  has(rows[8], 'function', 'meta.embedded.block.terrane');
  has(rows[8], 'function', 'keyword.control.terrane');
  lacks(rows[10], ']', 'meta.embedded.block.terrane-doc');
  has(rows[11], 'function', 'keyword.control.terrane');
  lacks(rows[11], 'function', 'text.html.markdown');
});
