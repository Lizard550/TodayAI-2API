(() => {
  const root = document.getElementById('root');
  let lastView = '';

  function renderLogin(message) {
    root.innerHTML =
      '<div class="login">' +
        '<form class="login-card lg lg-hero" id="login-form" novalidate>' +
          '<div class="login-mark">' + UI.icon('shield') + '</div>' +
          '<h1>Admin access</h1>' +
          '<p>Enter the admin key to manage this bridge.</p>' +
          '<div class="field">' +
            '<label for="ak">Admin key</label>' +
            '<input class="input" id="ak" type="password" autocomplete="off" ' +
              'spellcheck="false" placeholder="paste your key">' +
          '</div>' +
          '<p class="login-err" id="lerr" role="alert">' + (message ? UI.esc(message) : '') + '</p>' +
          '<button class="btn btn-primary btn-block" type="submit" id="login-btn">Unlock</button>' +
          '<p class="login-foot">' + UI.icon('lock') + 'Kept in this tab only</p>' +
        '</form>' +
      '</div>';

    const form = document.getElementById('login-form');
    const input = document.getElementById('ak');
    const errEl = document.getElementById('lerr');
    const btn = document.getElementById('login-btn');

    setTimeout(() => input.focus(), 60);

    form.addEventListener('submit', async (e) => {
      e.preventDefault();
      const key = input.value.trim();
      if (!key) {
        errEl.textContent = 'Enter a key first.';
        input.focus();
        return;
      }

      btn.disabled = true;
      btn.textContent = 'Checking';
      errEl.textContent = '';
      AdminAPI.setToken(key);

      try {
        await AdminAPI.listKeys();
        mountShell();
        await Store.load();
        UI.toast('Unlocked', 'ok');
      } catch (err) {
        AdminAPI.setToken('');
        btn.disabled = false;
        btn.textContent = 'Unlock';
        errEl.textContent =
          err.code === 'network'
            ? 'Network unreachable. Check the bridge is running.'
            : 'That key was rejected.';
        input.value = '';
        input.focus();
      }
    });
  }

  function lock(message) {
    lastView = '';
    AdminAPI.setToken('');
    Store.set({
      keys: [],
      accounts: [],
      loaded: false,
      loading: false,
      error: null,
      view: 'keys',
      q: '',
      filter: 'all',
      fresh: false,
    });
    renderLogin(message);
  }

  function bindStore() {
    if (window.__tbBound) return;
    window.__tbBound = true;
    Store.subscribe((s) => {
      if (!document.getElementById('main')) return;
      if (s.view !== lastView) {
        lastView = s.view;
        renderView();
        return;
      }
      if (s.view === 'keys') paint();
      else if (s.view === 'accounts') paintAccounts();
      syncRail();
    });
  }

  function mountShell() {
    lastView = '';
    root.innerHTML =
      '<div class="shell">' +
        '<aside class="rail">' +
          '<div class="brand">' +
            '<div class="brand-mark">' + UI.icon('bolt') + '</div>' +
            '<div class="brand-text"><strong>Today</strong><span>Bridge admin</span></div>' +
          '</div>' +
          '<nav class="nav" aria-label="Sections">' +
            '<a class="nav-item" href="#keys" data-view="keys">' + UI.icon('list') + '<span>Keys</span></a>' +
            '<a class="nav-item" href="#accounts" data-view="accounts">' + UI.icon('user') + '<span>Accounts</span></a>' +
            '<a class="nav-item" href="#logs" data-view="logs">' + UI.icon('clock') + '<span>Logs</span></a>' +
            '<a class="nav-item" href="#settings" data-view="settings">' + UI.icon('sliders') + '<span>Settings</span></a>' +
          '</nav>' +
          '<div class="rail-quota">' +
            '<div class="rq-head">Pool</div>' +
            '<div class="rq-val" id="rq-val">-</div>' +
            '<div class="track" id="rq-track"><div class="fill" id="rq-fill" style="width:0%"></div></div>' +
          '</div>' +
          '<div class="rail-foot"><button class="btn btn-ghost btn-block" data-act="lock">' +
            UI.icon('lock') + 'Lock</button></div>' +
        '</aside>' +
        '<main class="main" id="main"></main>' +
      '</div>';

    root.querySelector('.nav').addEventListener('click', (e) => {
      const link = e.target.closest('[data-view]');
      if (!link) return;
      e.preventDefault();
      Store.set({ view: link.dataset.view });
    });

    const main = document.getElementById('main');

    main.addEventListener('click', (e) => {
      const seg = e.target.closest('.seg button');
      if (seg) {
        Store.set({ filter: seg.dataset.filter });
        return;
      }

      const hit = e.target.closest('[data-act]');
      if (!hit) return;
      const act = hit.dataset.act;
      if (act === 'log-refresh') { loadLogs(); return; }
      if (act === 'log-clear') {
        AdminAPI.clearLogs()
          .then(() => { UI.toast('Log cleared'); loadLogs(); })
          .catch((err) => UI.toast(err.message, 'err'));
        return;
      }

      if (act === 'refresh') return doRefresh(hit);
      if (act === 'new') return createModal();
      if (act === 'clear-filter') return Store.set({ q: '', filter: 'all' });
      if (act === 'otp-start') return otpModal();
      if (act === 'social-start') return socialStart(hit);
      if (act === 'cookie-add') return cookieModal();
      if (act === 'account-remove') return removeAccount(hit);

      const key = Store.get().keys.filter((k) => k.id === hit.dataset.id)[0];
      if (!key) return;

      if (act === 'toggle') toggleKey(hit, key);
      else if (act === 'menu') openRowMenu(hit, key);
    });

    main.addEventListener('input', (e) => {
      if (e.target.id === 'q') Store.set({ q: e.target.value });
    });

    bindStore();
    renderView();

    if (!window.__lockBound) {
      window.__lockBound = true;
      document.addEventListener('click', (e) => {
        if (e.target.closest('[data-act="lock"]')) lock();
      });
    }
  }

  function doRefresh(btn) {
    const glyph = btn.querySelector('.ico');
    btn.disabled = true;
    if (glyph) glyph.classList.add('spin');
    Store.load().then(() => {
      btn.disabled = false;
      if (glyph) glyph.classList.remove('spin');
    });
  }

  function syncRail() {
    const s = Store.get();
    root.querySelectorAll('.nav-item').forEach((item) => {
      if (item.dataset.view === s.view) item.setAttribute('aria-current', 'page');
      else item.removeAttribute('aria-current');
    });
    const val = document.getElementById('rq-val');
    const fill = document.getElementById('rq-fill');
    if (val && fill) {
      const total = s.info.accounts || 0;
      const usable = s.info.usable || 0;
      val.textContent = usable + ' of ' + total + ' usable';
      fill.style.width = (total ? (usable / total) * 100 : 0).toFixed(0) + '%';
    }
  }

  function renderView() {
    const main = document.getElementById('main');
    if (!main) return;
    const s = Store.get();
    syncRail();
    if (s.view === 'logs') renderLogs(main);
    else if (s.view === 'settings') renderSettings(main);
    else if (s.view === 'accounts') renderAccounts(main);
    else renderKeys(main);
    main.dataset.view = s.view;
  }

  function renderKeys(main) {
    const s = Store.get();

    main.innerHTML =
      '<header class="topbar">' +
        '<div><h1>API keys</h1><p class="sub" id="head-sub">Loading</p></div>' +
        '<div class="topbar-actions">' +
          '<button class="btn" data-act="refresh">' + UI.icon('refresh') + 'Refresh</button>' +
          '<button class="btn btn-primary" data-act="new">' + UI.icon('plus') + 'New key</button>' +
        '</div>' +
      '</header>' +
      '<section class="stats lg">' +
        '<div class="stat"><div class="stat-label">' + UI.icon('bolt') + 'Tokens used</div>' +
          '<div class="stat-value" id="st-tokens">-</div><div class="stat-sub" id="st-tokens-sub">-</div></div>' +
        '<div class="stat"><div class="stat-label">' + UI.icon('activity') + 'Requests</div>' +
          '<div class="stat-value" id="st-req">-</div><div class="stat-sub" id="st-req-sub">-</div></div>' +
        '<div class="stat"><div class="stat-label">' + UI.icon('key') + 'Active keys</div>' +
          '<div class="stat-value" id="st-active">-</div><div class="stat-sub" id="st-active-sub">-</div></div>' +
        '<div class="stat"><div class="stat-label">' + UI.icon('gauge') + 'Plan</div>' +
          '<div class="stat-value" id="st-plan">-</div><div class="stat-sub">from the account</div></div>' +
      '</section>' +
      '<section class="panel lg">' +
        '<div class="panel-head">' +
          '<div class="seg" role="group" aria-label="Filter keys">' +
            '<button data-filter="all" aria-pressed="true">All</button>' +
            '<button data-filter="active" aria-pressed="false">Active</button>' +
            '<button data-filter="revoked" aria-pressed="false">Revoked</button>' +
          '</div>' +
          '<label class="search">' + UI.icon('search') +
            '<input id="q" type="search" placeholder="Search name or id" ' +
              'autocomplete="off" spellcheck="false" aria-label="Search keys">' +
          '</label>' +
        '</div>' +
        '<div class="rows" id="rows"></div>' +
      '</section>';

    const q = document.getElementById('q');
    if (q && s.q) q.value = s.q;
    paint();
  }

  function paint() {
    const s = Store.get();
    const rows = document.getElementById('rows');
    if (!rows) return;

    document.querySelectorAll('.seg button').forEach((b) => {
      b.setAttribute('aria-pressed', String(b.dataset.filter === s.filter));
    });

    const headSub = document.getElementById('head-sub');

    if (!s.loaded && !s.error) {
      if (headSub) headSub.textContent = 'Loading';
      rows.innerHTML = UI.skeletonRows();
      return;
    }

    if (s.error) {
      if (headSub) headSub.textContent = 'Could not load';
      rows.innerHTML =
        '<div class="empty"><div class="empty-ico">' + UI.icon('alert') + '</div>' +
        '<p>' + UI.esc(s.error) + '</p>' +
        '<button class="btn" data-act="refresh">Try again</button></div>';
      return;
    }

    const q = s.q.trim().toLowerCase();
    const list = s.keys.filter((k) => {
      if (s.filter === 'active' && k.status !== 'active') return false;
      if (s.filter === 'revoked' && k.status === 'active') return false;
      if (!q) return true;
      return (
        (k.name || '').toLowerCase().includes(q) ||
        (k.id || '').toLowerCase().includes(q)
      );
    });

    let tokens = 0;
    let requests = 0;
    let active = 0;
    s.keys.forEach((k) => {
      tokens += (k.quota && k.quota.used_tokens) || 0;
      requests += (k.quota && k.quota.used_requests) || 0;
      if (k.status === 'active') active += 1;
    });

    const set = (id, value) => {
      const node = document.getElementById(id);
      if (node) node.textContent = value;
    };
    set('st-tokens', UI.fmt(tokens));
    set('st-tokens-sub', s.keys.length + ' keys tracked');
    set('st-req', UI.fmt(requests));
    set('st-req-sub', requests && s.keys.length ? UI.fmt(Math.round(requests / s.keys.length)) + ' avg' : 'no traffic yet');
    set('st-active', String(active));
    set('st-active-sub', (s.keys.length - active) + ' revoked');
    set('st-plan', s.info.plan || '-');

    if (headSub) {
      headSub.textContent = list.length + ' of ' + s.keys.length + ' shown';
    }

    if (!list.length) {
      rows.innerHTML = s.keys.length
        ? '<div class="empty"><div class="empty-ico">' + UI.icon('search') + '</div>' +
          '<p>No key matches this filter.</p>' +
          '<button class="btn" data-act="clear-filter">Clear</button></div>'
        : '<div class="empty"><div class="empty-ico">' + UI.icon('key') + '</div>' +
          '<p>No api key yet. Create one so a client can connect.</p>' +
          '<button class="btn btn-primary" data-act="new">New key</button></div>';
      return;
    }

    rows.innerHTML = list.map(UI.rowHTML).join('');
  }

  function createModal() {
    const content =
      UI.field('f-name', 'Name', '', { placeholder: 'laptop' }) +
      '<div class="srow" style="padding-left:0;padding-right:0">' +
        UI.field('f-tokens', 'Token quota', '', { placeholder: 'unlimited' }) +
        UI.field('f-requests', 'Request quota', '', { placeholder: 'unlimited' }) +
      '</div>' +
      UI.field('f-rpm', 'Requests per minute', '0', { placeholder: '0 for no limit' }) +
      UI.field('f-reset', 'Quota window', 'none', {
        options: [['none', 'never'], ['daily', 'daily'], ['weekly', 'weekly'], ['monthly', 'monthly']],
      });

    const m = UI.modal({
      title: 'New api key',
      sub: 'Leave a quota empty for no limit. Suffixes K, M and B are accepted.',
      content,
      footer:
        '<button class="btn" data-close>Cancel</button>' +
        '<button class="btn btn-primary" data-go>Create</button>',
    });

    m.el.querySelector('[data-go]').addEventListener('click', async () => {
      const btn = m.el.querySelector('[data-go]');
      const name = m.el.querySelector('#f-name').value.trim();
      if (!name) {
        UI.toast('The key needs a name', 'warn');
        return;
      }
      btn.disabled = true;
      btn.textContent = 'Creating';
      try {
        const out = await AdminAPI.createKey({
          name,
          tokens: m.el.querySelector('#f-tokens').value.trim(),
          requests: m.el.querySelector('#f-requests').value.trim(),
          rpm: Number(m.el.querySelector('#f-rpm').value.trim() || 0),
          reset: m.el.querySelector('#f-reset').value,
        });
        m.close();
        await Store.load();
        revealSecret(out.secret, name);
      } catch (err) {
        btn.disabled = false;
        btn.textContent = 'Create';
        UI.toast(err.message, 'err');
      }
    });
  }

  function revealSecret(secret, name) {
    const m = UI.modal({
      title: 'Key ready',
      sub: 'Copy ' + name + ' now. The panel only keeps the masked form.',
      content:
        '<div class="secret" id="sec">' + UI.esc(secret) + '</div>' +
        '<p class="sub" style="margin-top:12px">Use it as the bearer token for the OpenAI route or the x-api-key header for the Anthropic route.</p>',
      footer:
        '<button class="btn" data-copy>' + UI.icon('copy') + 'Copy</button>' +
        '<button class="btn btn-primary" data-close>Done</button>',
    });
    m.el.querySelector('[data-copy]').addEventListener('click', async () => {
      try {
        await navigator.clipboard.writeText(secret);
        UI.toast('Copied', 'ok');
      } catch (_) {
        UI.toast('Select the text and copy it by hand', 'warn');
      }
    });
  }

  function toggleKey(btn, key) {
    const next = key.status === 'active' ? 'revoked' : 'active';
    btn.disabled = true;
    AdminAPI.setStatus(key.id, next)
      .then(() => Store.load())
      .then(() => UI.toast('The key is now ' + next, 'ok'))
      .catch((err) => UI.toast(err.message, 'err'))
      .finally(() => { btn.disabled = false; });
  }

  function openRowMenu(anchor, key) {
    UI.menu(anchor, [
      {
        key: 'topup',
        icon: 'plus',
        label: 'Add tokens',
        onSelect: () => {
          const m = UI.modal({
            title: 'Add tokens',
            sub: key.name,
            content: UI.field('f-add', 'Amount', '', { placeholder: '1M' }),
            footer:
              '<button class="btn" data-close>Cancel</button>' +
              '<button class="btn btn-primary" data-go>Add</button>',
          });
          m.el.querySelector('[data-go]').addEventListener('click', async () => {
            const amount = m.el.querySelector('#f-add').value.trim();
            try {
              await AdminAPI.topup(key.id, amount);
              m.close();
              await Store.load();
              UI.toast('Quota updated', 'ok');
            } catch (err) {
              UI.toast(err.message, 'err');
            }
          });
        },
      },
      {
        key: 'reset',
        icon: 'refresh',
        label: 'Reset counters',
        onSelect: async () => {
          try {
            await AdminAPI.resetCounters(key.id);
            await Store.load();
            UI.toast('Counters are back to zero', 'ok');
          } catch (err) {
            UI.toast(err.message, 'err');
          }
        },
      },
      { sep: true },
      {
        key: 'del',
        icon: 'trash',
        label: 'Delete key',
        danger: true,
        onSelect: async () => {
          const sure = await UI.confirm({
            title: 'Delete this key',
            body: 'The client using ' + key.name + ' loses access right away.',
            confirmText: 'Delete',
            danger: true,
          });
          if (!sure) return;
          try {
            await AdminAPI.deleteKey(key.id);
            await Store.load();
            UI.toast('Key deleted', 'ok');
          } catch (err) {
            UI.toast(err.message, 'err');
          }
        },
      },
    ]);
  }

  function renderAccounts(main) {
    main.innerHTML =
      '<header class="topbar">' +
        '<div><h1>Accounts</h1><p class="sub">Sessions in the pool</p></div>' +
        '<div class="topbar-actions">' +
          '<button class="btn" data-act="cookie-add">' + UI.icon('key') + 'Paste cookie</button>' +
          '<button class="btn btn-primary" data-act="otp-start">' + UI.icon('mail') + 'Email code</button>' +
        '</div>' +
      '</header>' +
      '<section class="panel lg" style="margin-bottom:18px">' +
        '<div class="panel-head"><span class="ph-title">Loaded sessions</span></div>' +
        '<div id="account-list"><div class="srow"><div class="d">loading</div></div></div>' +
      '</section>' +
      '<section class="panel lg">' +
        '<div class="panel-head"><span class="ph-title">Google login</span></div>' +
        '<div class="srow">' +
          '<div><div class="k">Open a link</div>' +
            '<div class="d">Finish the Google login in a browser, then paste the session cookie from the devtools cookie list.</div></div>' +
          '<div class="v"><button class="btn" data-act="social-start">Open link</button></div>' +
        '</div>' +
      '</section>';

    Store.loadAccounts().then(() => paintAccounts());
  }

  function paintAccounts() {
    const box = document.getElementById('account-list');
    if (!box) return;
    const list = Store.get().accounts;
    if (!list.length) {
      box.innerHTML = '<div class="srow"><div class="d">No session yet. Add one with the email code or a pasted cookie.</div></div>';
      return;
    }
    box.innerHTML = list
      .map((a) =>
        '<div class="srow">' +
          '<div><div class="k">' + UI.esc(a.label) + '</div>' +
            '<div class="d">user ' + UI.esc(a.uid || 'unknown') +
              (a.proxy ? ' - with proxy' : ' - direct') + '</div></div>' +
          '<div class="v">' + (a.cooling ? 'cooling down' : 'ready') +
            '<button class="ibtn" style="margin-left:10px" data-act="account-remove" data-index="' +
              a.index + '" aria-label="Remove account">' + UI.icon('trash') + '</button></div>' +
        '</div>'
      )
      .join('');
  }

  function removeAccount(btn) {
    const index = Number(btn.dataset.index);
    UI.confirm({
      title: 'Remove this session',
      body: 'The bridge rewrites data.txt without this cookie.',
      confirmText: 'Remove',
      danger: true,
    }).then(async (sure) => {
      if (!sure) return;
      try {
        await AdminAPI.removeAccount(index);
        await Store.loadAccounts();
        paintAccounts();
        UI.toast('Session removed', 'ok');
      } catch (err) {
        UI.toast(err.message, 'err');
      }
    });
  }

  function otpModal() {
    const m = UI.modal({
      title: 'Email code login',
      sub: 'The code arrives from today.ai. Send it first, then paste the code.',
      content:
        UI.field('f-email', 'Email', '', { type: 'email', placeholder: 'name@gmail.com' }) +
        '<div style="margin-top:12px" id="otp-slot"></div>',
      footer:
        '<button class="btn" data-close>Close</button>' +
        '<button class="btn" data-send>Send code</button>' +
        '<button class="btn btn-primary" data-verify disabled>Verify</button>',
    });

    const sendBtn = m.el.querySelector('[data-send]');
    const verifyBtn = m.el.querySelector('[data-verify]');
    let current = '';

    sendBtn.addEventListener('click', async () => {
      const email = m.el.querySelector('#f-email').value.trim();
      if (!email.includes('@')) {
        UI.toast('That email looks incomplete', 'warn');
        return;
      }
      sendBtn.disabled = true;
      sendBtn.textContent = 'Sending';
      try {
        await AdminAPI.sendOtp(email);
        current = email;
        UI.toast('Code sent to ' + email, 'ok');
        m.el.querySelector('#otp-slot').innerHTML =
          UI.field('f-otp', 'Code from the email', '', { placeholder: '123456' });
        verifyBtn.disabled = false;
      } catch (err) {
        UI.toast(err.message, 'err');
      }
      sendBtn.disabled = false;
      sendBtn.textContent = 'Send again';
    });

    verifyBtn.addEventListener('click', async () => {
      const otp = m.el.querySelector('#f-otp');
      if (!current || !otp || !otp.value.trim()) {
        UI.toast('Paste the code first', 'warn');
        return;
      }
      verifyBtn.disabled = true;
      verifyBtn.textContent = 'Checking';
      try {
        const out = await AdminAPI.verifyOtp(current, otp.value.trim());
        m.close();
        await Store.loadAccounts();
        paintAccounts();
        UI.toast('Session ' + out.label + ' saved', 'ok');
      } catch (err) {
        verifyBtn.disabled = false;
        verifyBtn.textContent = 'Verify';
        UI.toast(err.message, 'err');
      }
    });
  }

  function cookieModal() {
    const m = UI.modal({
      title: 'Paste a session cookie',
      sub: 'Paste the value or the whole cookie line.',
      content:
        '<div class="field"><label for="f-cookie">Cookie</label>' +
        '<textarea class="input" id="f-cookie" rows="4" spellcheck="false" ' +
        'placeholder="__Secure-better-auth.session_token=..."></textarea></div>',
      footer:
        '<button class="btn" data-close>Cancel</button>' +
        '<button class="btn btn-primary" data-go>Save</button>',
    });
    m.el.querySelector('[data-go]').addEventListener('click', async () => {
      const btn = m.el.querySelector('[data-go]');
      const cookie = m.el.querySelector('#f-cookie').value.trim();
      if (!cookie) {
        UI.toast('The box is empty', 'warn');
        return;
      }
      btn.disabled = true;
      btn.textContent = 'Checking';
      try {
        const out = await AdminAPI.addCookie(cookie);
        m.close();
        await Store.loadAccounts();
        paintAccounts();
        UI.toast('Session ' + out.label + ' saved', 'ok');
      } catch (err) {
        btn.disabled = false;
        btn.textContent = 'Save';
        UI.toast(err.message, 'err');
      }
    });
  }

  function socialStart(btn) {
    btn.disabled = true;
    AdminAPI.socialLink()
      .then((out) => {
        const m = UI.modal({
          title: 'Google login',
          sub: 'Open the link, finish the login, then paste the cookie from devtools.',
          content:
            '<div class="secret" style="word-break:break-all">' + UI.esc(out.link) + '</div>',
          footer:
            '<button class="btn" data-close>Close</button>' +
            '<button class="btn btn-primary" data-open>Open link</button>',
        });
        m.el.querySelector('[data-open]').addEventListener('click', () => {
          window.open(out.link, '_blank', 'noopener');
        });
      })
      .catch((err) => UI.toast(err.message, 'err'))
      .finally(() => { btn.disabled = false; });
  }

  let logTimer = null;

  function stamp(seconds) {
    const d = new Date(seconds * 1000);
    const pad = (n) => String(n).padStart(2, '0');
    return pad(d.getHours()) + ':' + pad(d.getMinutes()) + ':' + pad(d.getSeconds());
  }

  function renderLogs(main) {
    main.innerHTML =
      '<header class="topbar">' +
        '<div><h1>Request log</h1><p class="sub" id="log-sub">Reading the last calls</p></div>' +
        '<div class="topbar-actions">' +
          '<button class="btn" data-act="log-refresh">' + UI.icon('refresh') + 'Refresh</button>' +
          '<button class="btn btn-ghost" data-act="log-clear">' + UI.icon('trash') + 'Clear</button>' +
        '</div>' +
      '</header>' +
      '<section class="panel lg">' +
        '<div class="panel-head">' +
          '<span class="ph-title">Live trail</span>' +
          '<label class="search">' + UI.icon('search') +
            '<input id="log-q" type="search" placeholder="Filter by key, route, model, ip" ' +
              'autocomplete="off" spellcheck="false" aria-label="Filter log">' +
          '</label>' +
        '</div>' +
        '<div class="log-head"><span>time</span><span>key</span><span>route</span>' +
          '<span>model</span><span>status</span><span>tokens</span><span>ms</span><span>source</span></div>' +
        '<div class="logs" id="logs"></div>' +
      '</section>';

    const input = document.getElementById('log-q');
    let timer = null;
    input.addEventListener('input', () => {
      clearTimeout(timer);
      timer = setTimeout(() => loadLogs(), 220);
    });
    loadLogs();
    clearInterval(logTimer);
    logTimer = setInterval(() => {
      if (Store.get().view === 'logs') loadLogs();
      else clearInterval(logTimer);
    }, 5000);
  }

  function loadLogs() {
    const box = document.getElementById('logs');
    if (!box) return;
    const q = (document.getElementById('log-q') || {}).value || '';
    AdminAPI.listLogs(q, 300)
      .then((out) => {
        const items = (out && out.logs) || [];
        const sub = document.getElementById('log-sub');
        const held = out.total || 0;
        if (sub) sub.textContent = items.length + ' of ' + held + ' calls';
        if (!items.length) {
          const filtered = q.trim().length > 0;
          box.innerHTML = '<div class="empty"><div class="empty-ico">' + UI.icon('clock') +
            '</div><h3>' + (filtered ? 'No match' : 'Nothing yet') + '</h3><p>' +
            (filtered ? 'Try another key, route or ip.' : 'Calls to the bridge will appear here.') +
            '</p></div>';
          return;
        }
        box.innerHTML = items.map((e) => {
          const cls = e.status === 200 ? 'ok' : e.status >= 500 ? 'bad' : 'warn';
          const who = e.mode === 'stream' ? e.status + ' sse' : String(e.status);
          return '<div class="logrow">' +
            '<span class="lt">' + stamp(e.at) + '</span>' +
            '<span class="lk">' + UI.esc(e.key) + '</span>' +
            '<span class="lr">' + UI.esc(e.route) + '</span>' +
            '<span class="lm">' + UI.esc(e.model) + '</span>' +
            '<span class="ls ' + cls + '">' + UI.esc(who) + '</span>' +
            '<span class="ln">' + (e.tokens || 0) + '</span>' +
            '<span class="ln">' + (e.ms || 0) + '</span>' +
            '<span class="lx" title="' + UI.esc(e.ua) + '">' + UI.esc(e.ip) + '</span>' +
            '</div>';
        }).join('');
      })
      .catch((err) => UI.toast(err.message, 'err'));
  }

  function renderSettings(main) {
    const s = Store.get();
    const endpoints = [
      ['GET', '/v1/models', 'model list'],
      ['POST', '/v1/chat/completions', 'OpenAI chat'],
      ['POST', '/v1/messages', 'Anthropic messages'],
      ['GET', '/admin/keys', 'list keys'],
      ['POST', '/admin/keys', 'create a key'],
      ['DELETE', '/admin/keys/:id', 'delete a key'],
      ['POST', '/admin/accounts', 'add a cookie'],
      ['GET', '/admin/state', 'runtime snapshot'],
    ];

    main.innerHTML =
      '<header class="topbar"><div><h1>Settings</h1><p class="sub">Session and runtime</p></div></header>' +
      '<section class="panel lg" style="margin-bottom:18px">' +
        '<div class="panel-head"><span class="ph-title">Session</span></div>' +
        '<div class="srow"><div><div class="k">Admin key</div>' +
          '<div class="d">Kept in sessionStorage for this tab only</div></div>' +
          '<div class="v">' + (AdminAPI.token() ? 'active' : 'not set') + '</div></div>' +
        '<div class="srow"><div><div class="k">Origin</div>' +
          '<div class="d">Requests stay on the same origin</div></div>' +
          '<div class="v">' + UI.esc(location.origin) + '</div></div>' +
        '<div class="srow"><div><div class="k">Accounts</div>' +
          '<div class="d">Sessions currently in the pool</div></div>' +
          '<div class="v">' + (s.info.accounts || 0) + '</div></div>' +
        '<div class="srow"><div><div class="k">Models</div>' +
          '<div class="d">Reported by the account</div></div>' +
          '<div class="v">' + UI.esc((s.info.models || []).join(', ') || '-') + '</div></div>' +
      '</section>' +
      '<section class="panel lg">' +
        '<div class="panel-head"><span class="ph-title">Endpoints</span></div>' +
        endpoints.map((e) => {
          const cls = e[0] === 'GET' ? 'get' : e[0] === 'POST' ? 'post' : e[0] === 'PUT' ? 'put' : 'del';
          return '<div class="ep"><span class="m ' + cls + '">' + e[0] + '</span>' +
            '<span class="p">' + UI.esc(e[1]) + '</span>' +
            '<span class="d">' + UI.esc(e[2]) + '</span></div>';
        }).join('') +
      '</section>';
  }

  function boot() {
    bindStore();
    if (!AdminAPI.token()) {
      renderLogin('');
      return;
    }
    mountShell();
    Store.load().then(() => Store.loadAccounts());
  }

  boot();
})();
