const UI = (() => {
  const ICONS = {
    key: '<circle cx="15.2" cy="8.8" r="3.4"/><path d="M12.8 11.2 4.5 19.5v-2.6h2.6v-2.6h2.6l2.5-2.5"/>',
    list: '<path d="M4 6.5h16M4 12h16M4 17.5h10"/>',
    sliders: '<path d="M4 8h9M17.5 8H20M4 16h3.5M12 16h8"/><circle cx="15.2" cy="8" r="2.1"/><circle cx="9.8" cy="16" r="2.1"/>',
    plus: '<path d="M12 5.5v13M5.5 12h13"/>',
    refresh: '<path d="M19.5 11a7.5 7.5 0 1 0-2.2 6.1"/><path d="M19.5 5v6h-6"/>',
    trash: '<path d="M4.5 7h15M9.5 7V4.6h5V7M6.8 7l1 12.4h8.4L17.2 7M10.2 10.6v5.6M13.8 10.6v5.6"/>',
    copy: '<rect x="9" y="9" width="10.5" height="11" rx="2.2"/><path d="M15 5.6A1.6 1.6 0 0 0 13.4 4H6.2A2.2 2.2 0 0 0 4 6.2v8.4A1.6 1.6 0 0 0 5.6 16"/>',
    check: '<path d="M5 12.4 9.6 17 19 7"/>',
    x: '<path d="M6.5 6.5l11 11M17.5 6.5l-11 11"/>',
    bolt: '<path d="M13.2 3 5.5 13.8h4.9L10 21l7.6-10.9h-4.8L13.2 3z"/>',
    bridge: '<path d="M3.4 8.3h17.2"/><path d="M4.8 8.3v11.2M19.2 8.3v11.2"/><path d="M4.8 19.5c0-4.5 3.2-7.6 7.2-7.6s7.2 3.1 7.2 7.6"/>',
    shield: '<path d="M12 3.2 19 6v5.4c0 4.5-2.9 7.9-7 9.4-4.1-1.5-7-4.9-7-9.4V6l7-2.8z"/>',
    more: '<path d="M6.4 12h.01M12 12h.01M17.6 12h.01"/>',
    search: '<circle cx="11" cy="11" r="6.2"/><path d="M19.8 19.8 15.7 15.7"/>',
    lock: '<rect x="5" y="10.2" width="14" height="9.8" rx="2.4"/><path d="M8.4 10.2V7.6a3.6 3.6 0 1 1 7.2 0v2.6"/>',
    alert: '<circle cx="12" cy="12" r="8.6"/><path d="M12 7.8v4.9M12 16.1h.01"/>',
    activity: '<path d="M3 12.5h3.8L9.3 6l4.2 12 2.2-5.5H21"/>',
    gauge: '<path d="M4.2 17.4a8.4 8.4 0 1 1 15.6 0"/><path d="M12 13.4 15.6 9.8"/>',
    user: '<circle cx="12" cy="8.4" r="3.6"/><path d="M4.8 20c1.4-3.6 4-5.4 7.2-5.4s5.8 1.8 7.2 5.4"/>',
    clock: '<circle cx="12" cy="12" r="8.6"/><path d="M12 7.6V12l3 1.9"/>',
    mail: '<rect x="3.5" y="5.5" width="17" height="13" rx="2.6"/><path d="M4.4 7.4 12 13l7.6-5.6"/>',
    spark: '<path d="M12 3.5 13.9 9l5.6 2-5.6 2-1.9 5.5-1.9-5.5L4.5 11l5.6-2L12 3.5z"/>',
    code: '<path d="M9.2 7.4 4.6 12l4.6 4.6M14.8 7.4 19.4 12l-4.6 4.6"/>',
    paperclip: '<path d="M20.6 11.9 12 20.5a5.7 5.7 0 0 1-8-8l8.2-8.2a3.8 3.8 0 1 1 5.4 5.4l-8.2 8.2a1.9 1.9 0 0 1-2.7-2.7l7.6-7.6"/>',
    send: '<path d="M12 19.4V5.2M12 5.2 5.6 11.6M12 5.2l6.4 6.4"/>',
    chevron: '<path d="M6.8 9.6 12 14.8l5.2-5.2"/>',
    external: '<path d="M13.6 4.8h5.6v5.6"/><path d="M19.2 4.8 11.4 12.6"/><path d="M17.6 13.8v4.4a1.8 1.8 0 0 1-1.8 1.8H6.6a1.8 1.8 0 0 1-1.8-1.8V9a1.8 1.8 0 0 1 1.8-1.8h4.4"/>',
    stop: '<rect x="7" y="7" width="10" height="10" rx="2"/>',
  };

  function icon(name, cls) {
    const body = ICONS[name] || ICONS.key;
    return (
      '<svg class="ico' + (cls ? ' ' + cls : '') + '" viewBox="0 0 24 24" fill="none" ' +
      'stroke="currentColor" stroke-width="1.6" stroke-linecap="round" ' +
      'stroke-linejoin="round" aria-hidden="true">' + body + '</svg>'
    );
  }

  const ESC_MAP = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };

  function esc(value) {
    return String(value == null ? '' : value).replace(/[&<>"']/g, (c) => ESC_MAP[c]);
  }

  function round1(v) {
    return String(Math.round(v * 10) / 10).replace(/\.0$/, '');
  }

  function fmt(n) {
    if (n == null || isNaN(n)) return '-';
    n = Number(n);
    if (n === 0) return '0';
    if (n >= 1e9) return round1(n / 1e9) + 'B';
    if (n >= 1e6) return round1(n / 1e6) + 'M';
    if (n >= 1e3) return round1(n / 1e3) + 'K';
    return String(n);
  }

  function cap(n) {
    return n === 0 || n == null ? 'unlimited' : fmt(n);
  }

  function pct(used, limit) {
    if (!limit) return null;
    return Math.max(0, Math.min(100, (used / limit) * 100));
  }

  function fillClass(p) {
    if (p == null) return '';
    if (p >= 90) return 'bad';
    if (p >= 70) return 'warn';
    return '';
  }

  function reduced() {
    return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  }

  function countUp(node, value, format) {
    if (!node) return;
    const paint = format || fmt;
    const from = Number(node.dataset.v || 0);
    node.dataset.v = String(value);
    if (reduced() || from === value) {
      node.textContent = paint(value);
      return;
    }
    const start = performance.now();
    const span = 640;
    function step(now) {
      const t = Math.min(1, (now - start) / span);
      const eased = 1 - Math.pow(1 - t, 3);
      const v = from + (value - from) * eased;
      node.textContent = paint(value < 1000 ? Math.round(v) : v);
      if (t < 1) requestAnimationFrame(step);
    }
    requestAnimationFrame(step);
  }

  function toast(message, kind) {
    const host = document.getElementById('toasts');
    if (!host) return;
    const node = document.createElement('div');
    node.className = 'toast' + (kind ? ' ' + kind : '');
    const glyph = kind === 'ok' ? 'check' : kind === 'err' ? 'alert' : 'bolt';
    node.innerHTML = icon(glyph) + '<span>' + esc(message) + '</span>';
    host.appendChild(node);
    setTimeout(() => {
      node.classList.add('out');
      setTimeout(() => node.remove(), 240);
    }, 3400);
  }

  let openCount = 0;

  function modal(opts) {
    const scrim = document.createElement('div');
    scrim.className = 'scrim';

    const box = document.createElement('div');
    box.className = 'modal lg lg-pop';
    box.setAttribute('role', 'dialog');
    box.setAttribute('aria-modal', 'true');
    box.setAttribute('aria-labelledby', 'modal-title');
    box.setAttribute('tabindex', '-1');
    if (opts.width) box.style.maxWidth = opts.width + 'px';

    const head = document.createElement('div');
    head.className = 'modal-head';
    head.innerHTML =
      '<h2 id="modal-title">' + esc(opts.title) + '</h2>' +
      (opts.sub ? '<p>' + esc(opts.sub) + '</p>' : '');
    box.appendChild(head);

    if (opts.content) {
      const body = document.createElement('div');
      body.className = 'modal-body';
      body.innerHTML = opts.content;
      box.appendChild(body);
    }

    if (opts.footer) {
      const foot = document.createElement('div');
      foot.className = 'modal-foot';
      foot.innerHTML = opts.footer;
      box.appendChild(foot);
    }

    scrim.appendChild(box);
    document.body.appendChild(scrim);

    openCount += 1;
    document.body.classList.add('is-locked');

    const previous = document.activeElement;
    let closed = false;

    function focusables() {
      return box.querySelectorAll(
        'a[href],button:not([disabled]),input:not([disabled]),select:not([disabled]),' +
        'textarea:not([disabled]),[tabindex]:not([tabindex="-1"])'
      );
    }

    function onKey(e) {
      if (e.key === 'Escape') {
        e.preventDefault();
        close();
        return;
      }
      if (e.key !== 'Tab') return;
      const f = focusables();
      if (!f.length) return;
      const first = f[0];
      const last = f[f.length - 1];
      if (e.shiftKey && document.activeElement === first) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && document.activeElement === last) {
        e.preventDefault();
        first.focus();
      }
    }

    function close() {
      if (closed) return;
      closed = true;
      document.removeEventListener('keydown', onKey, true);
      scrim.classList.add('closing');
      setTimeout(() => {
        scrim.remove();
        openCount -= 1;
        if (openCount <= 0) {
          openCount = 0;
          document.body.classList.remove('is-locked');
        }
        if (opts.onClose) opts.onClose();
        if (previous && previous.focus) {
          try { previous.focus(); } catch (_) {}
        }
      }, 240);
    }

    document.addEventListener('keydown', onKey, true);
    scrim.addEventListener('mousedown', (e) => {
      if (e.target === scrim) close();
    });
    scrim.addEventListener('click', (e) => {
      if (e.target.closest('[data-close]')) close();
    });

    requestAnimationFrame(() => {
      let target = box.querySelector('input:not([type="hidden"]),select,textarea');
      if (!target) target = box.querySelector('.modal-foot .btn-primary,.modal-foot .btn-danger');
      (target || box).focus();
    });

    return { el: box, scrim, close };
  }

  function confirm(opts) {
    return new Promise((resolve) => {
      let settled = false;
      const m = modal({
        title: opts.title,
        sub: opts.body,
        width: 396,
        footer:
          '<button class="btn" data-close>Cancel</button>' +
          '<button class="btn ' + (opts.danger ? 'btn-danger' : 'btn-primary') + '" data-yes>' +
          esc(opts.confirmText || 'Confirm') + '</button>',
        onClose: () => {
          if (!settled) { settled = true; resolve(false); }
        },
      });
      m.el.querySelector('[data-yes]').addEventListener('click', () => {
        settled = true;
        m.close();
        resolve(true);
      });
    });
  }

  let menuEl = null;

  function closeMenu() {
    if (menuEl) { menuEl.remove(); menuEl = null; }
    document.removeEventListener('click', onMenuOutside, true);
    document.removeEventListener('keydown', onMenuKey, true);
    window.removeEventListener('scroll', closeMenu, true);
  }

  function onMenuOutside(e) {
    if (menuEl && !menuEl.contains(e.target)) closeMenu();
  }

  function onMenuKey(e) {
    if (e.key === 'Escape') { e.stopPropagation(); closeMenu(); }
  }

  function menu(anchor, items) {
    closeMenu();

    const node = document.createElement('div');
    node.className = 'menu';
    node.innerHTML = items
      .map((it) =>
        it.sep
          ? '<div class="sep"></div>'
          : '<button data-k="' + esc(it.key) + '"' + (it.danger ? ' class="danger"' : '') + '>' +
            icon(it.icon || 'bolt') + esc(it.label) + '</button>'
      )
      .join('');
    document.body.appendChild(node);
    menuEl = node;

    const r = anchor.getBoundingClientRect();
    const w = node.offsetWidth;
    const h = node.offsetHeight;
    let left = Math.min(r.right - w, window.innerWidth - w - 12);
    left = Math.max(12, left);
    let top = r.bottom + 8;
    if (top + h > window.innerHeight - 12) {
      top = Math.max(12, r.top - h - 8);
      node.classList.add('up');
    }
    node.style.left = left + 'px';
    node.style.top = top + 'px';

    node.addEventListener('click', (e) => {
      const btn = e.target.closest('[data-k]');
      if (!btn) return;
      closeMenu();
      const hit = items.filter((i) => i.key === btn.dataset.k)[0];
      if (hit && hit.onSelect) hit.onSelect();
    });

    setTimeout(() => {
      document.addEventListener('click', onMenuOutside, true);
      document.addEventListener('keydown', onMenuKey, true);
      window.addEventListener('scroll', closeMenu, true);
    }, 0);
  }

  function meter(label, used, limit) {
    const p = pct(used, limit);
    const width = p == null ? 100 : p;
    return (
      '<div class="meter">' +
        '<div class="meter-top"><span>' + label + '</span>' +
          '<b>' + fmt(used) + ' / ' + cap(limit) + '</b></div>' +
        '<div class="track"><div class="fill ' + fillClass(p) + '" ' +
          'style="--w:' + width.toFixed(1) + '%"></div></div>' +
      '</div>'
    );
  }

  function rowHTML(key, index) {
    const q = key.quota || {};
    const revoked = key.status !== 'active';
    const name = key.name || 'unnamed';

    return (
      '<div class="row' + (revoked ? ' is-off' : '') + '" data-id="' + esc(key.id) +
        '" style="--i:' + (index || 0) + '">' +
        '<div class="r-main">' +
          '<div class="r-name">' +
            '<span class="nm">' + esc(name) + '</span>' +
            (key.secret_masked ? '<span class="tag">' + esc(key.secret_masked) + '</span>' : '') +
          '</div>' +
          '<div class="r-id">' + esc(key.id) +
            (key.rpm ? ' - ' + key.rpm + ' rpm' : ' - no rate limit') +
            (q.reset && q.reset !== 'none' ? ' - resets ' + esc(q.reset) : '') + '</div>' +
        '</div>' +
        '<div class="r-meters">' +
          meter('tokens', q.used_tokens, q.tokens) +
          meter('requests', q.used_requests, q.requests) +
        '</div>' +
        '<div class="r-actions">' +
          '<button class="switch" role="switch" aria-checked="' + String(!revoked) + '"' +
            ' aria-label="' + (revoked ? 'Activate ' : 'Revoke ') + esc(name) + '"' +
            ' data-act="toggle" data-id="' + esc(key.id) + '"></button>' +
          '<button class="ibtn" aria-label="More actions for ' + esc(name) + '"' +
            ' data-act="menu" data-id="' + esc(key.id) + '">' + icon('more') + '</button>' +
        '</div>' +
      '</div>'
    );
  }

  function skeletonRows() {
    let out = '';
    for (let i = 0; i < 3; i++) {
      out +=
        '<div class="row" style="pointer-events:none;--i:' + i + '">' +
          '<div class="r-main">' +
            '<div class="sk" style="width:38%;height:12px"></div>' +
            '<div class="sk" style="width:56%;height:9px;margin-top:9px"></div>' +
          '</div>' +
          '<div class="r-meters">' +
            '<div class="meter"><div class="sk" style="height:4px;margin-top:18px"></div></div>' +
            '<div class="meter"><div class="sk" style="height:4px;margin-top:18px"></div></div>' +
          '</div>' +
          '<div class="r-actions"><div class="sk" style="width:40px;height:24px;border-radius:999px"></div></div>' +
        '</div>';
    }
    return out;
  }

  let selMenu = null;
  let selAnchor = null;

  function closeSel() {
    if (selMenu) { selMenu.remove(); selMenu = null; }
    if (selAnchor) {
      selAnchor.setAttribute('aria-expanded', 'false');
      selAnchor = null;
    }
    document.removeEventListener('click', onSelOutside, true);
    document.removeEventListener('keydown', onSelKey, true);
    window.removeEventListener('scroll', closeSel, true);
    window.removeEventListener('resize', closeSel, true);
  }

  function onSelOutside(e) {
    if (!selMenu) return;
    if (selMenu.contains(e.target) || (selAnchor && selAnchor.contains(e.target))) return;
    closeSel();
  }

  function onSelKey(e) {
    if (!selMenu) return;
    const opts = Array.prototype.slice.call(selMenu.querySelectorAll('[data-i]'));
    const at = opts.indexOf(document.activeElement);
    if (e.key === 'Escape') { e.stopPropagation(); closeSel(); return; }
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const next = e.key === 'ArrowDown'
        ? Math.min(opts.length - 1, at + 1)
        : Math.max(0, at < 0 ? opts.length - 1 : at - 1);
      if (opts[next]) opts[next].focus();
    }
  }

  function openSel(btn) {
    const wrap = btn.closest('.sel');
    const native = wrap && wrap.querySelector('select');
    if (!native) return;
    closeSel();

    const node = document.createElement('div');
    node.className = 'menu sel-menu';
    node.setAttribute('role', 'listbox');
    node.innerHTML = Array.prototype.map.call(native.options, (o, i) =>
      '<button type="button" role="option" data-i="' + i + '"' +
        ' aria-selected="' + (i === native.selectedIndex) + '">' +
        '<span class="mi-t">' + esc(o.textContent) + '</span>' +
        '<span class="mi-c">' + (i === native.selectedIndex ? icon('check', 'ico-sm') : '') + '</span>' +
      '</button>'
    ).join('');

    document.body.appendChild(node);
    selMenu = node;
    selAnchor = btn;

    const r = btn.getBoundingClientRect();
    node.style.minWidth = Math.round(r.width) + 'px';
    node.style.left = Math.round(r.left) + 'px';
    node.style.top = Math.round(r.bottom + 6) + 'px';

    const box = node.getBoundingClientRect();
    if (box.bottom > window.innerHeight - 10) {
      node.style.top = Math.max(10, r.top - box.height - 6) + 'px';
      node.classList.add('up');
    }
    if (box.right > window.innerWidth - 10) {
      node.style.left = Math.max(10, window.innerWidth - box.width - 10) + 'px';
    }

    btn.setAttribute('aria-expanded', 'true');
    const on = node.querySelector('[aria-selected="true"]') || node.firstElementChild;
    if (on) on.focus({ preventScroll: true });

    node.addEventListener('click', (e) => {
      const hit = e.target.closest('[data-i]');
      if (!hit) return;
      const index = Number(hit.dataset.i);
      closeSel();
      if (native.selectedIndex === index) return;
      native.selectedIndex = index;
      syncSel(native);
      native.dispatchEvent(new Event('change', { bubbles: true }));
    });

    setTimeout(() => {
      document.addEventListener('click', onSelOutside, true);
      document.addEventListener('keydown', onSelKey, true);
      window.addEventListener('scroll', closeSel, true);
      window.addEventListener('resize', closeSel, true);
    }, 0);
  }

  function syncSel(native) {
    const wrap = native.closest('.sel');
    if (!wrap) return;
    const val = wrap.querySelector('.sel-val');
    const opt = native.options[native.selectedIndex];
    if (val && opt) val.textContent = opt.textContent;
  }

  function sel(id, options, value, cls) {
    const cur = options.filter((o) => String(o[0]) === String(value))[0] || options[0];
    return (
      '<div class="sel' + (cls ? ' ' + cls : '') + '">' +
        '<select id="' + id + '" tabindex="-1" aria-hidden="true">' +
          options.map((o) =>
            '<option value="' + esc(o[0]) + '"' +
            (String(o[0]) === String(value) ? ' selected' : '') + '>' + esc(o[1]) + '</option>'
          ).join('') +
        '</select>' +
        '<button class="sel-btn" type="button" data-sel aria-haspopup="listbox" aria-expanded="false">' +
          '<span class="sel-val">' + esc(cur ? cur[1] : '') + '</span>' +
          icon('chevron', 'ico-sm') +
        '</button>' +
      '</div>'
    );
  }

  document.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-sel]');
    if (btn) { e.preventDefault(); openSel(btn); }
  });

  function field(id, label, value, opts) {
    opts = opts || {};
    let control;
    if (opts.options) {
      control = sel(id, opts.options, value);
    } else {
      control =
        '<input class="input" id="' + id + '" type="' + (opts.type || 'text') + '"' +
        ' value="' + esc(value == null ? '' : value) + '"' +
        (opts.placeholder ? ' placeholder="' + esc(opts.placeholder) + '"' : '') +
        (opts.autocomplete ? ' autocomplete="' + opts.autocomplete + '"' : '') + '>';
    }
    return '<div class="field"><label for="' + id + '">' + esc(label) + '</label>' + control + '</div>';
  }

  return {
    icon, esc, fmt, cap, pct, fillClass, reduced, countUp,
    toast, modal, confirm, menu, closeMenu,
    meter, rowHTML, skeletonRows, field, sel, syncSel,
  };
})();

window.UI = UI;
