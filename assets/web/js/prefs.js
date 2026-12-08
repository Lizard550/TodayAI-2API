const Prefs = (() => {
  const KEY = 'tb.prefs';
  const state = { theme: 'dark', locale: 'en' };
  const listeners = new Set();

  function load() {
    let saved = null;
    try {
      saved = JSON.parse(localStorage.getItem(KEY) || 'null');
    } catch (err) {
      saved = null;
    }
    if (saved && (saved.theme === 'light' || saved.theme === 'dark')) state.theme = saved.theme;
    else if (window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches) state.theme = 'light';
    if (saved && typeof saved.locale === 'string') state.locale = saved.locale;
    else {
      const nav = (navigator.language || 'en').toLowerCase();
      if (nav.indexOf('id') === 0) state.locale = 'id';
      else if (nav.indexOf('zh-tw') === 0 || nav.indexOf('zh-hk') === 0) state.locale = 'zh-TW';
      else if (nav.indexOf('zh') === 0) state.locale = 'zh-CN';
      else if (nav.indexOf('pt') === 0) state.locale = 'pt-BR';
      else if (nav.indexOf('ja') === 0) state.locale = 'ja';
      else if (nav.indexOf('ko') === 0) state.locale = 'ko';
    }
  }

  function save() {
    try {
      localStorage.setItem(KEY, JSON.stringify(state));
    } catch (err) {}
  }

  function apply() {
    const root = document.documentElement;
    root.setAttribute('data-theme', state.theme);
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) meta.setAttribute('content', state.theme === 'light' ? '#e8ebf1' : '#08080a');
  }

  function emit() {
    listeners.forEach((fn) => fn(state));
  }

  function setTheme(theme) {
    if (theme !== 'light' && theme !== 'dark') return;
    state.theme = theme;
    save();
    apply();
    emit();
  }

  function setLocale(locale) {
    state.locale = locale;
    save();
    I18N.set(locale);
    emit();
  }

  function subscribe(fn) {
    listeners.add(fn);
    return () => listeners.delete(fn);
  }

  load();
  apply();

  return {
    get theme() { return state.theme; },
    get locale() { return state.locale; },
    setTheme,
    setLocale,
    subscribe,
    apply,
  };
})();

window.Prefs = Prefs;
