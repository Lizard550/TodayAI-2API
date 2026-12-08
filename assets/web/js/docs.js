const DocsPage = (() => {
  let cache = null;

  function localize(text) {
    return String(text || '').replace(/(?:localhost|127\.0\.0\.1):\d+/g, location.host);
  }

  const KEY_STORE = 'tb_test_key';

  function testKey() {
    return sessionStorage.getItem(KEY_STORE) || '';
  }

  function saveKey(value) {
    if (value) sessionStorage.setItem(KEY_STORE, value);
    else sessionStorage.removeItem(KEY_STORE);
  }

  function syncHint() {
    const bar = document.getElementById('doc-key-bar');
    const hint = document.getElementById('dk-hint');
    if (!bar || !hint) return;
    const live = !!testKey();
    bar.classList.toggle('on', live);
    hint.textContent = live ? 'Live run with this key' : 'Uses the admin proxy';
  }

  function dots(method) {
    return (
      '<span class="traffic" aria-hidden="true">' +
      '<span class="tl tl-r"></span><span class="tl tl-y"></span><span class="tl tl-g"></span>' +
      '</span>' +
      '<span class="traffic-method">' + UI.esc(method) + '</span>'
    );
  }

  function block(id, label, text, kind) {
    return (
      '<div class="codebox" data-box="' + UI.esc(id) + '">' +
        '<div class="codebox-top">' + dots(kind) +
          '<span class="codebox-label">' + UI.esc(label) + '</span>' +
          '<span class="codebox-acts">' +
            '<button class="btn btn-sm" data-copy="' + UI.esc(id) + '">Copy</button>' +
          '</span>' +
        '</div>' +
        '<pre class="code" id="code-' + UI.esc(id) + '">' + UI.esc(text) + '</pre>' +
      '</div>'
    );
  }

  function card(sample, index) {
    return (
      '<article class="doc-card" data-id="' + UI.esc(sample.id) + '" style="--i:' + (index || 0) + '">' +
        '<header class="doc-head">' +
          '<h3>' + UI.esc(sample.title) + '</h3>' +
          '<span class="pill">' + UI.esc(sample.method) + ' ' + UI.esc(sample.path) + '</span>' +
        '</header>' +
        '<p class="doc-note">' + UI.esc(sample.note) + '</p>' +
        block(sample.id, 'request', localize(sample.curl), sample.method) +
        '<div class="doc-acts">' +
          '<button class="btn btn-tinted" data-run="' + UI.esc(sample.id) + '">Run</button>' +
          '<span class="doc-status" data-status="' + UI.esc(sample.id) + '"></span>' +
        '</div>' +
        '<div class="doc-out" data-out="' + UI.esc(sample.id) + '" hidden>' +
          '<div class="codebox">' +
            '<div class="codebox-top">' + dots('') +
              '<span class="codebox-label">live response</span>' +
              '<span class="codebox-acts"><button class="btn btn-sm" data-copy="out-' + UI.esc(sample.id) + '">Copy</button></span>' +
            '</div>' +
            '<pre class="code" id="code-out-' + UI.esc(sample.id) + '"></pre>' +
          '</div>' +
        '</div>' +
        '<details class="doc-sample"><summary>Example response</summary>' +
          block('sample-' + sample.id, 'sample', sample.response, '') +
        '</details>' +
      '</article>'
    );
  }

  function copy(text, btn) {
    const done = () => {
      const before = btn.textContent;
      btn.textContent = 'Copied';
      setTimeout(() => { btn.textContent = before; }, 1200);
    };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done).catch(() => {});
      return;
    }
    const area = document.createElement('textarea');
    area.value = text;
    document.body.appendChild(area);
    area.select();
    document.execCommand('copy');
    area.remove();
    done();
  }

  function pretty(text) {
    try {
      return JSON.stringify(JSON.parse(text), null, 2);
    } catch (_) {
      return text;
    }
  }

  async function run(id, btn) {
    const status = document.querySelector('[data-status="' + id + '"]');
    const out = document.querySelector('[data-out="' + id + '"]');
    const pre = document.getElementById('code-out-' + id);
    const key = testKey();
    const sample = (cache || []).filter((s) => s.id === id)[0];
    btn.disabled = true;
    btn.textContent = 'Running';
    if (status) status.textContent = '';
    try {
      const res = key && sample ? await AdminAPI.runLive(sample, key) : await AdminAPI.runDoc(id);
      const ok = res.status >= 200 && res.status < 300;
      if (status) {
        status.textContent = (key ? 'live · ' : 'proxy · ') + res.status + ' in ' + res.ms + ' ms';
        status.className = 'doc-status ' + (ok ? 'ok' : 'bad');
      }
      if (out) out.hidden = false;
      if (pre) pre.textContent = pretty(res.body || '');
    } catch (err) {
      if (status) {
        status.textContent = err.message;
        status.className = 'doc-status bad';
      }
    } finally {
      btn.disabled = false;
      btn.textContent = 'Run';
    }
  }

  function render(main) {
    main.innerHTML =
      '<header class="topbar"><div><h1>Docs</h1>' +
      '<p class="sub">Every route with a live run. Copy a curl or press Run and read the real response here.</p></div></header>' +
      '<div class="doc-key" id="doc-key-bar">' +
        '<span class="dk-label">API key</span>' +
        '<input class="input dk-input" id="doc-key" type="password" spellcheck="false" ' +
          'autocomplete="off" placeholder="sk-..." aria-label="API key for live runs">' +
        '<span class="dk-hint" id="dk-hint">Uses the admin proxy</span>' +
      '</div>' +
      '<div class="doc-wrap" id="doc-wrap"><p class="sub">Loading</p></div>';
    const wrap = document.getElementById('doc-wrap');

    const input = document.getElementById('doc-key');
    input.value = testKey();
    syncHint();
    input.addEventListener('input', () => {
      saveKey(input.value.trim());
      syncHint();
    });

    const ready = cache ? Promise.resolve(cache) : AdminAPI.listDocs();
    ready
      .then((samples) => {
        cache = samples;
        if (!samples.length) {
          wrap.innerHTML = '<p class="sub">No samples yet.</p>';
          return;
        }
        wrap.innerHTML = samples.map((sample, index) => card(sample, index)).join('');
        wrap.addEventListener('click', (event) => {
          const runBtn = event.target.closest('[data-run]');
          if (runBtn) {
            run(runBtn.getAttribute('data-run'), runBtn);
            return;
          }
          const copyBtn = event.target.closest('[data-copy]');
          if (!copyBtn) return;
          const pre = document.getElementById('code-' + copyBtn.getAttribute('data-copy'));
          if (pre) copy(pre.textContent, copyBtn);
        });
      })
      .catch((err) => {
        wrap.innerHTML = '<p class="sub">' + UI.esc(err.message) + '</p>';
      });
  }

  return { render };
})();

window.DocsPage = DocsPage;
