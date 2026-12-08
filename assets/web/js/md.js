const MD = (() => {
  function esc(text) {
    return String(text == null ? '' : text)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function inline(text) {
    let out = esc(text);
    out = out.replace(/`([^`]+)`/g, (_, code) => '<code class="md-inline">' + code + '</code>');
    out = out.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
    out = out.replace(/(^|[^*])\*([^*\n]+)\*/g, '$1<em>$2</em>');
    out = out.replace(/~~([^~]+)~~/g, '<del>$1</del>');
    out = out.replace(/\[([^\]]+)\]\((https?:[^)\s]+)\)/g,
      '<a href="$2" target="_blank" rel="noopener noreferrer">$1</a>');
    return out;
  }

  function codeBlock(lang, body) {
    const label = lang ? esc(lang) : 'text';
    return '<div class="md-code">' +
      '<div class="md-code-head"><span class="md-lang">' + label + '</span>' +
      '<button type="button" class="md-copy" data-copy aria-label="Copy code">Copy</button></div>' +
      '<pre class="md-pre"><code>' + esc(body.replace(/\n$/, '')) + '</code></pre></div>';
  }

  function render(source) {
    const text = String(source == null ? '' : source).replace(/\r\n/g, '\n');
    const lines = text.split('\n');
    const out = [];
    let index = 0;
    while (index < lines.length) {
      const line = lines[index];
      const fence = /^\s*```\s*([\w+#.-]*)\s*$/.exec(line);
      if (fence) {
        const lang = fence[1] || '';
        const body = [];
        index += 1;
        while (index < lines.length && !/^\s*```\s*$/.test(lines[index])) {
          body.push(lines[index]);
          index += 1;
        }
        index += 1;
        out.push(codeBlock(lang, body.join('\n')));
        continue;
      }
      if (/^\s*$/.test(line)) {
        index += 1;
        continue;
      }
      if (/^\s*(---|\*\*\*|___)\s*$/.test(line)) {
        out.push('<hr class="md-hr">');
        index += 1;
        continue;
      }
      const head = /^\s*(#{1,4})\s+(.*)$/.exec(line);
      if (head) {
        const level = Math.min(head[1].length + 2, 6);
        out.push('<h' + level + ' class="md-h">' + inline(head[2]) + '</h' + level + '>');
        index += 1;
        continue;
      }
      if (/^\s*>\s?/.test(line)) {
        const body = [];
        while (index < lines.length && /^\s*>\s?/.test(lines[index])) {
          body.push(lines[index].replace(/^\s*>\s?/, ''));
          index += 1;
        }
        out.push('<blockquote class="md-quote">' + inline(body.join(' ')) + '</blockquote>');
        continue;
      }
      if (/^\s*([-*+]|\d+[.)])\s+/.test(line)) {
        const ordered = /^\s*\d+[.)]\s+/.test(line);
        const items = [];
        while (index < lines.length && /^\s*([-*+]|\d+[.)])\s+/.test(lines[index])) {
          items.push(lines[index].replace(/^\s*([-*+]|\d+[.)])\s+/, ''));
          index += 1;
        }
        const tag = ordered ? 'ol' : 'ul';
        out.push('<' + tag + ' class="md-list">' + items.map((item) =>
          '<li>' + inline(item) + '</li>').join('') + '</' + tag + '>');
        continue;
      }
      const para = [];
      while (index < lines.length && !/^\s*$/.test(lines[index]) &&
        !/^\s*```/.test(lines[index]) && !/^\s*#{1,4}\s+/.test(lines[index]) &&
        !/^\s*>\s?/.test(lines[index]) && !/^\s*([-*+]|\d+[.)])\s+/.test(lines[index])) {
        para.push(lines[index]);
        index += 1;
      }
      out.push('<p class="md-p">' + inline(para.join(' ')) + '</p>');
    }
    return out.join('');
  }

  function legacy(text) {
    const area = document.createElement('textarea');
    area.value = text;
    area.setAttribute('readonly', '');
    area.style.position = 'fixed';
    area.style.opacity = '0';
    document.body.appendChild(area);
    area.select();
    let ok = false;
    try { ok = document.execCommand('copy'); } catch (err) { ok = false; }
    document.body.removeChild(area);
    return ok;
  }

  function copy(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      return navigator.clipboard.writeText(text).catch(() => {
        if (!legacy(text)) throw new Error('copy failed');
      });
    }
    return Promise.resolve().then(() => {
      if (!legacy(text)) throw new Error('copy failed');
    });
  }

  function select(node) {
    const range = document.createRange();
    range.selectNodeContents(node);
    const sel = window.getSelection();
    if (!sel) return;
    sel.removeAllRanges();
    sel.addRange(range);
  }

  function arm(root) {
    if (!root || root.dataset.mdArmed === '1') return;
    root.dataset.mdArmed = '1';
    root.addEventListener('click', (event) => {
      const hit = event.target.closest('[data-copy]');
      if (!hit) return;
      const block = hit.closest('.md-code');
      const code = block && block.querySelector('code');
      if (!code) return;
      copy(code.textContent).then(() => {
        hit.textContent = 'Copied';
        setTimeout(() => { hit.textContent = 'Copy'; }, 1400);
      }).catch(() => {
        select(code);
        hit.textContent = 'Selected, press Ctrl C';
      });
    });
  }

  return { render, esc, arm };
})();

window.MD = MD;
