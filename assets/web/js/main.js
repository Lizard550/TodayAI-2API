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

    setTimeout(() => input.focus(), 80);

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
      info: {},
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
    const brand =
      '<div class="brand">' +
        '<div class="brand-mark">' + UI.icon('bridge') + '</div>' +
        '<div class="brand-text"><strong>Today AI</strong><span>Bridge admin</span></div>' +
      '</div>';

    root.innerHTML =
      '<div class="shell">' +
        '<header class="mbar">' + brand +
          '<button class="mbar-btn" id="nav-toggle" aria-label="Open menu"' +
            ' aria-expanded="false" aria-controls="rail">' +
            '<span class="mbar-glyph" aria-hidden="true"><i></i><i></i><i></i></span>' +
          '</button>' +
        '</header>' +
        '<aside class="rail" id="rail" tabindex="-1">' +
          brand +
          '<nav class="nav" aria-label="Sections">' +
            '<span class="nav-pill" aria-hidden="true"></span>' +
            '<a class="nav-item" href="#keys" data-view="keys">' + UI.icon('list') + '<span>Keys</span></a>' +
            '<a class="nav-item" href="#accounts" data-view="accounts">' + UI.icon('user') + '<span>Accounts</span></a>' +
            '<a class="nav-item" href="#chat" data-view="chat">' + UI.icon('spark') + '<span>Chat</span></a>' +
            '<a class="nav-item" href="#logs" data-view="logs">' + UI.icon('clock') + '<span>Logs</span></a>' +
            '<a class="nav-item" href="#docs" data-view="docs">' + UI.icon('code') + '<span>Docs</span></a>' +
            '<a class="nav-item" href="#settings" data-view="settings">' + UI.icon('sliders') + '<span>Settings</span></a>' +
          '</nav>' +
          '<div class="rail-quota">' +
            '<div class="rq-row"><span class="rq-head">Pool</span>' +
              '<span class="rq-val" id="rq-val">-</span></div>' +
            '<div class="track" id="rq-track"><div class="fill" id="rq-fill" style="--w:0%"></div></div>' +
          '</div>' +
          '<div class="rail-foot"><button class="btn btn-ghost btn-block" data-act="lock">' +
            UI.icon('lock') + 'Lock</button>' +
            '<div class="rail-build" id="rail-build"></div></div>' +
        '</aside>' +
        '<div class="drawer-scrim" id="scrim"></div>' +
        '<main class="main" id="main"></main>' +
      '</div>';

    const rail = document.getElementById('rail');
    const toggle = document.getElementById('nav-toggle');
    const scrim = document.getElementById('scrim');
    let drawerOpen = false;

    function setDrawer(open, restoreFocus) {
      drawerOpen = open;
      rail.classList.toggle('is-open', open);
      scrim.classList.toggle('is-on', open);
      toggle.setAttribute('aria-expanded', String(open));
      toggle.setAttribute('aria-label', open ? 'Close menu' : 'Open menu');
      document.body.classList.toggle('is-drawer', open);
      if (open) {
        movePill();
        setTimeout(() => {
          if (drawerOpen) rail.focus({ preventScroll: true });
        }, 180);
      } else if (restoreFocus) {
        toggle.focus({ preventScroll: true });
      }
    }

    toggle.addEventListener('click', () => setDrawer(!drawerOpen, false));
    scrim.addEventListener('click', () => setDrawer(false, true));

    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && drawerOpen) {
        e.stopPropagation();
        setDrawer(false, true);
      }
    }, true);

    window.addEventListener('resize', () => {
      if (drawerOpen && window.innerWidth > 900) setDrawer(false, false);
    });

    let dragX = 0;
    let dragFrom = 0;
    let dragging = false;

    rail.addEventListener('pointerdown', (e) => {
      if (!drawerOpen || e.button !== 0) return;
      dragging = true;
      dragFrom = e.clientX;
      dragX = 0;
      rail.style.transition = 'none';
    });

    rail.addEventListener('pointermove', (e) => {
      if (!dragging) return;
      dragX = Math.max(0, e.clientX - dragFrom);
      rail.style.transform = 'translateX(' + dragX + 'px)';
    });

    function endDrag() {
      if (!dragging) return;
      dragging = false;
      rail.style.transition = '';
      rail.style.transform = '';
      if (dragX > rail.offsetWidth * 0.32) setDrawer(false, false);
      dragX = 0;
    }

    rail.addEventListener('pointerup', endDrag);
    rail.addEventListener('pointercancel', endDrag);

    root.querySelector('.nav').addEventListener('click', (e) => {
      const link = e.target.closest('[data-view]');
      if (!link) return;
      e.preventDefault();
      Store.set({ view: link.dataset.view });
      if (drawerOpen) setDrawer(false, false);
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
          .then(() => { UI.toast('Log cleared'); logSig = ''; loadLogs(); })
          .catch((err) => UI.toast(err.message, 'err'));
        return;
      }

      if (act === 'refresh') return doRefresh(hit);
      if (act === 'new') return createModal();
      if (act === 'clear-filter') return Store.set({ q: '', filter: 'all' });
      if (act === 'otp-start') return otpModal();
      if (act === 'social-start') return socialStart(hit);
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

    let pending = 0;
    window.addEventListener('resize', () => {
      if (pending) return;
      pending = requestAnimationFrame(() => {
        pending = 0;
        movePill();
        moveSeg();
      });
    });
  }

  function movePill() {
    const nav = root.querySelector('.nav');
    const pill = nav && nav.querySelector('.nav-pill');
    if (!nav || !pill) return;
    const active = nav.querySelector('.nav-item[aria-current="page"]');
    if (!active) {
      pill.classList.remove('on');
      return;
    }
    const a = active.getBoundingClientRect();
    const n = nav.getBoundingClientRect();
    pill.style.width = a.width + 'px';
    pill.style.height = a.height + 'px';
    pill.style.transform = 'translate(' + (a.left - n.left) + 'px,' + (a.top - n.top) + 'px)';
    pill.classList.add('on');
  }

  function moveSeg() {
    document.querySelectorAll('.seg').forEach((seg) => {
      const thumb = seg.querySelector('.seg-thumb');
      if (!thumb) return;
      const on = seg.querySelector('button[aria-pressed="true"]');
      if (!on) {
        thumb.classList.remove('on');
        return;
      }
      const s = seg.getBoundingClientRect();
      const b = on.getBoundingClientRect();
      thumb.style.width = b.width + 'px';
      thumb.style.transform = 'translateX(' + (b.left - s.left - 3) + 'px)';
      thumb.classList.add('on');
    });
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
    movePill();
    const val = document.getElementById('rq-val');
    const fill = document.getElementById('rq-fill');
    const stamp = document.getElementById('rail-build');
    if (stamp && s.info) stamp.textContent = 'build ' + s.info.build + ' · v' + s.info.version;
    if (val && fill) {
      const total = s.info.accounts || 0;
      const usable = s.info.usable || 0;
      val.textContent = usable + ' of ' + total + ' usable';
      fill.style.setProperty('--w', (total ? (usable / total) * 100 : 0).toFixed(0) + '%');
    }
  }

  function renderView() {
    const main = document.getElementById('main');
    if (!main) return;
    const s = Store.get();
    main.dataset.view = s.view;
    syncRail();
    if (s.view !== 'chat') {
      const html = document.documentElement;
      html.style.scrollBehavior = 'auto';
      window.scrollTo(0, 0);
      html.style.scrollBehavior = '';
    }
    if (s.view === 'chat') window.ChatPage.render(main);
    else if (s.view === 'docs') window.DocsPage.render(main);
    else if (s.view === 'logs') renderLogs(main);
    else if (s.view === 'settings') renderSettings(main);
    else if (s.view === 'accounts') renderAccounts(main);
    else renderKeys(main);
    syncRail();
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
            '<span class="seg-thumb" aria-hidden="true"></span>' +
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
    moveSeg();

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

    UI.countUp(document.getElementById('st-tokens'), tokens, UI.fmt);
    UI.countUp(document.getElementById('st-req'), requests, UI.fmt);
    UI.countUp(document.getElementById('st-active'), active, String);

    const set = (id, value) => {
      const node = document.getElementById(id);
      if (node) node.textContent = value;
    };
    set('st-tokens-sub', s.keys.length + ' keys tracked');
    set('st-req-sub', requests && s.keys.length ? UI.fmt(Math.round(requests / s.keys.length)) + ' avg' : 'no traffic yet');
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
      '<div class="field-pair">' +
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
        '<p class="sub" style="margin-top:14px">Use it as the bearer token for the OpenAI route or the x-api-key header for the Anthropic route.</p>',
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
          '<button class="btn btn-primary" data-act="social-start">' + UI.icon('key') + 'Google login</button>' +
          '<button class="btn" data-act="otp-start">' + UI.icon('mail') + 'Email code</button>' +
        '</div>' +
      '</header>' +
      '<section class="panel lg" style="margin-bottom:20px">' +
        '<div class="panel-head"><span class="ph-title">Loaded sessions</span></div>' +
        '<div id="account-list"><div class="srow"><div class="d">loading</div></div></div>' +
      '</section>' +
      '<section class="panel lg">' +
        '<div class="panel-head"><span class="ph-title">Google login</span></div>' +
        '<div class="srow">' +
          '<div><div class="k">Open a link</div>' +
            '<div class="d">Open the link, finish the Google consent screen, then paste the callback link the browser lands on. The bridge trades that code for tokens.</div></div>' +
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
          '<div class="v"><span class="state' + (a.cooling ? ' cool' : '') + '">' +
            (a.cooling ? 'cooling down' : 'ready') + '</span>' +
            '<button class="ibtn" data-act="account-remove" data-index="' +
              a.index + '" aria-label="Remove account">' + UI.icon('trash') + '</button></div>' +
        '</div>'
      )
      .join('');
  }

  function removeAccount(btn) {
    const index = Number(btn.dataset.index);
    UI.confirm({
      title: 'Remove this session',
      body: 'The bridge rewrites data.txt and drops this session.',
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
        '<div style="margin-top:14px" id="otp-slot"></div>',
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

  function copyText(text, button) {
    const done = () => {
      if (!button) return;
      const was = button.textContent;
      button.textContent = 'Copied';
      setTimeout(() => { button.textContent = was; }, 1400);
    };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done).catch(() => fallbackCopy(text, done));
      return;
    }
    fallbackCopy(text, done);
  }

  function fallbackCopy(text, done) {
    const area = document.createElement('textarea');
    area.value = text;
    area.setAttribute('readonly', 'readonly');
    area.style.position = 'fixed';
    area.style.top = '-1000px';
    document.body.appendChild(area);
    area.select();
    try {
      document.execCommand('copy');
      done();
    } catch (err) {
      UI.toast('Copy failed, select the text by hand', 'warn');
    }
    document.body.removeChild(area);
  }

  function socialStart(btn) {
    btn.disabled = true;
    AdminAPI.oauthLink()
      .then((out) => {
        const before = (Store.get().accounts || []).length;
        const m = UI.modal({
          title: 'Google login',
          sub: 'Open the link, finish the consent screen, then paste the code or the callback link here.',
          content:
            '<div class="field"><label>Login link</label>' +
            '<div class="secret" id="f-link" style="word-break:break-all">' + UI.esc(out.link) + '</div>' +
            '<div class="btn-row">' +
            '<button class="btn" data-copy-link>Copy login link</button>' +
            '<button class="btn" data-copy-send>Send to device</button></div></div>' +
            '<div class="field" style="margin-top:14px"><label for="f-back">Code or callback link</label>' +
            '<input class="input" id="f-back" spellcheck="false" placeholder="today-connector://auth/callback?code=...">' +
            '<button class="btn" data-paste style="margin-top:9px">Paste from clipboard</button></div>' +
            '<div class="field" style="margin-top:14px"><div class="d">On a phone the Today app catches the callback, so the page never shows a code. Use the email code login there, or copy the address bar from a device without the app. This window closes by itself as soon as a new account appears.</div></div>',
          footer:
            '<button class="btn" data-close>Close</button>' +
            '<button class="btn" data-open>Open link</button>' +
            '<button class="btn btn-primary" data-go>Finish login</button>',
        });
        const poll = window.setInterval(async () => {
          if (!document.body.contains(m.el)) {
            window.clearInterval(poll);
            return;
          }
          try {
            await Store.loadAccounts();
          } catch (err) {
            return;
          }
          const now = (Store.get().accounts || []).length;
          if (now > before) {
            window.clearInterval(poll);
            m.close();
            paintAccounts();
            UI.toast('Account connected', 'ok');
          }
        }, 4000);
        m.el.querySelector('[data-open]').addEventListener('click', () => {
          window.open(out.link, '_blank', 'noopener');
        });
        m.el.querySelector('[data-copy-link]').addEventListener('click', (event) => {
          copyText(out.link, event.currentTarget);
        });
        m.el.querySelector('[data-copy-send]').addEventListener('click', (event) => {
          const text = 'Login link: ' + out.link;
          if (navigator.share) {
            navigator.share({ title: 'Today login', text: text }).catch(() => {});
            return;
          }
          copyText(out.link, event.currentTarget);
        });
        m.el.querySelector('[data-paste]').addEventListener('click', async (event) => {
          try {
            const text = await navigator.clipboard.readText();
            if (!text) {
              UI.toast('The clipboard is empty', 'warn');
              return;
            }
            m.el.querySelector('#f-back').value = text.trim();
            event.currentTarget.textContent = 'Pasted';
          } catch (err) {
            UI.toast('The browser blocked clipboard access, paste it by hand', 'warn');
          }
        });
        m.el.querySelector('[data-go]').addEventListener('click', async () => {
          const go = m.el.querySelector('[data-go]');
          const link = m.el.querySelector('#f-back').value.trim();
          if (!link) {
            UI.toast('Paste the code or the callback link first', 'warn');
            return;
          }
          go.disabled = true;
          go.textContent = 'Checking';
          try {
            const saved = await AdminAPI.oauthCode(link);
            window.clearInterval(poll);
            m.close();
            await Store.loadAccounts();
            paintAccounts();
            UI.toast('Session ' + saved.label + ' saved', 'ok');
          } catch (err) {
            go.disabled = false;
            go.textContent = 'Finish login';
            UI.toast(err.message, 'err');
          }
        });
      })
      .catch((err) => UI.toast(err.message, 'err'))
      .finally(() => { btn.disabled = false; });
  }

  let logTimer = null;
  let logWindow = { range: '', from: 0, to: 0 };
  let logSig = '';

  function stamp(seconds) {
    const d = new Date(seconds * 1000);
    const pad = (n) => String(n).padStart(2, '0');
    return pad(d.getHours()) + ':' + pad(d.getMinutes()) + ':' + pad(d.getSeconds());
  }

  function renderLogs(main) {
    logSig = '';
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
        '<div class="log-range" id="log-range">' +
          '<button class="chip on" data-range="">All</button>' +
          '<button class="chip" data-range="24h">24h</button>' +
          '<button class="chip" data-range="3d">3d</button>' +
          '<button class="chip" data-range="7d">7d</button>' +
          '<button class="chip" data-range="30d">30d</button>' +
          '<span class="log-dates">' +
            '<input class="input tiny" type="datetime-local" id="log-from" aria-label="From">' +
            '<span class="sep">to</span>' +
            '<input class="input tiny" type="datetime-local" id="log-to" aria-label="To">' +
            '<button class="btn btn-sm" data-act="log-apply">Apply</button>' +
          '</span>' +
        '</div>' +
        '<div class="log-head"><span>time</span><span>key</span><span>route</span>' +
          '<span>model</span><span>status</span><span>tokens</span><span>ms</span><span>source</span></div>' +
        '<div class="logs" id="logs"></div>' +
      '</section>';

    document.querySelectorAll('[data-range]').forEach((chip) => {
      chip.addEventListener('click', () => {
        document.querySelectorAll('[data-range]').forEach((other) => other.classList.remove('on'));
        chip.classList.add('on');
        logWindow = { range: chip.getAttribute('data-range'), from: 0, to: 0 };
        logSig = '';
        loadLogs();
      });
    });
    const apply = document.querySelector('[data-act="log-apply"]');
    if (apply) {
      apply.addEventListener('click', () => {
        const from = document.getElementById('log-from').value;
        const to = document.getElementById('log-to').value;
        logWindow = {
          range: '',
          from: from ? Math.floor(new Date(from).getTime() / 1000) : 0,
          to: to ? Math.floor(new Date(to).getTime() / 1000) : 0,
        };
        document.querySelectorAll('[data-range]').forEach((other) => other.classList.remove('on'));
        logSig = '';
        loadLogs();
      });
    }
    const input = document.getElementById('log-q');
    let timer = null;
    input.addEventListener('input', () => {
      clearTimeout(timer);
      timer = setTimeout(() => { logSig = ''; loadLogs(); }, 220);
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
    AdminAPI.listLogs(q, 300, logWindow)
      .then((out) => {
        const items = (out && out.logs) || [];
        const sub = document.getElementById('log-sub');
        const held = out.total || 0;
        if (sub) sub.textContent = items.length + ' of ' + held + ' calls';
        const sig = items.map((e) => e.at + e.route + e.status + e.key).join('|');
        if (sig === logSig) return;
        const first = logSig === '';
        logSig = sig;
        if (!items.length) {
          const filtered = q.trim().length > 0;
          box.innerHTML = '<div class="empty"><div class="empty-ico">' + UI.icon('clock') +
            '</div><h3>' + (filtered ? 'No match' : 'Nothing yet') + '</h3><p>' +
            (filtered ? 'Try another key, route or ip.' : 'Calls to the bridge will appear here.') +
            '</p></div>';
          return;
        }
        box.classList.toggle('stagger', first);
        box.classList.remove('logs-in');
        void box.offsetWidth;
        box.classList.add('logs-in');
        box.innerHTML = items.map((e, i) => {
          const cls = e.status === 200 ? 'ok' : e.status >= 500 ? 'bad' : 'warn';
          const who = e.mode === 'stream' ? e.status + ' sse' : String(e.status);
          return '<div class="logrow" style="--i:' + Math.min(i, 14) + '">' +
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
      ['POST', '/admin/login/oauth', 'start a google login'],
      ['POST', '/admin/login/code', 'finish a google login'],
      ['GET', '/admin/state', 'runtime snapshot'],
    ];

    const langOptions = I18N.LANGS;

    main.innerHTML =
      '<header class="topbar"><div><h1>Settings</h1><p class="sub">Session and runtime</p></div></header>' +
      '<section class="panel lg" style="margin-bottom:20px">' +
        '<div class="panel-head"><span class="ph-title">General</span></div>' +
        '<div class="srow"><div><div class="k">Appearance</div>' +
          '<div class="d">Select the display theme of the application.</div></div>' +
          '<div class="v ctl"><div class="seg" id="pref-theme" role="group" aria-label="Appearance">' +
            '<span class="seg-thumb" aria-hidden="true"></span>' +
            '<button type="button" data-theme-set="light" aria-pressed="' +
              String(Prefs.theme === 'light') + '">Light</button>' +
            '<button type="button" data-theme-set="dark" aria-pressed="' +
              String(Prefs.theme === 'dark') + '">Dark</button>' +
          '</div></div></div>' +
        '<div class="srow"><div><div class="k">Language</div>' +
          '<div class="d">Interface language. Applies right away.</div></div>' +
          '<div class="v ctl">' + UI.sel('pref-lang', langOptions, Prefs.locale, 'lang-sel') + '</div></div>' +
      '</section>' +
      '<section class="panel lg" style="margin-bottom:20px">' +
        '<div class="panel-head"><span class="ph-title">Session</span></div>' +
        '<div class="srow"><div><div class="k">Admin key</div>' +
          '<div class="d">Kept in sessionStorage for this tab only</div></div>' +
          '<div class="v">' + (AdminAPI.token() ? 'active' : 'not set') + '</div></div>' +
        '<div class="srow"><div><div class="k">Origin</div>' +
          '<div class="d">Requests stay on the same origin</div></div>' +
          '<div class="v">' + UI.esc(location.origin) + '</div></div>' +
        (s.info && s.info.tunnel
          ? '<div class="srow"><div><div class="k">Public link</div>' +
            '<div class="d">A cloudflare tunnel is live for port ' + UI.esc(String(s.info.tunnel.port)) + '</div></div>' +
            '<div class="v ctl"><div class="link-copy"><span class="link-text">' + UI.esc(s.info.tunnel.link) + '</span>' +
            '<button class="btn btn-sm" id="copy-link" type="button">Copy</button></div></div></div>'
          : '') +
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
      '</section>' +
      '<section class="panel lg" style="margin-top:20px">' +
        '<div class="panel-head"><span class="ph-title">About</span></div>' +
        '<div class="srow"><div><div class="k">Today AI</div>' +
          '<div class="d">Bridge admin console</div></div>' +
          '<div class="v">' +
            (s.info && s.info.build ? 'build ' + UI.esc(s.info.build) + ' · v' + UI.esc(s.info.version) : '-') +
          '</div></div>' +
        '<div class="srow"><div><div class="k">Official website</div></div>' +
          '<div class="v"><a class="btn btn-sm site-link" href="https://today.ai" target="_blank" ' +
            'rel="noopener noreferrer">today.ai' + UI.icon('external', 'ico-sm') + '</a></div></div>' +
      '</section>';

    const copyLink = document.getElementById('copy-link');
    if (copyLink) {
      copyLink.addEventListener('click', () => {
        const text = (s.info && s.info.tunnel && s.info.tunnel.link) || '';
        const done = () => {
          copyLink.textContent = 'Copied';
          setTimeout(() => { copyLink.textContent = 'Copy'; }, 1400);
        };
        const fallback = () => {
          const area = document.createElement('textarea');
          area.value = text;
          area.style.position = 'fixed';
          area.style.opacity = '0';
          document.body.appendChild(area);
          area.select();
          try { document.execCommand('copy'); done(); } catch (err) { copyLink.textContent = text; }
          document.body.removeChild(area);
        };
        if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(text).then(done).catch(fallback);
        } else {
          fallback();
        }
      });
    }

    const themeSeg = document.getElementById('pref-theme');
    themeSeg.addEventListener('click', (e) => {
      const hit = e.target.closest('[data-theme-set]');
      if (!hit) return;
      Prefs.setTheme(hit.dataset.themeSet);
      themeSeg.querySelectorAll('[data-theme-set]').forEach((b) => {
        b.setAttribute('aria-pressed', String(b.dataset.themeSet === Prefs.theme));
      });
      moveSeg();
    });
    moveSeg();

    const langSel = document.getElementById('pref-lang');
    langSel.addEventListener('change', () => {
      Prefs.setLocale(langSel.value);
      I18N.apply();
      moveSeg();
    });
  }

  function boot() {
    I18N.set(Prefs.locale);
    I18N.start();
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
