const Store = (() => {
  const state = {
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
  };

  const listeners = new Set();

  function get() {
    return state;
  }

  function subscribe(fn) {
    listeners.add(fn);
    return () => listeners.delete(fn);
  }

  function emit() {
    listeners.forEach((fn) => fn(state));
  }

  function set(patch) {
    Object.assign(state, patch);
    emit();
  }

  async function load() {
    if (state.loading) return;
    state.loading = true;
    state.error = null;
    emit();

    const firstLoad = !state.loaded;

    try {
      const keys = await AdminAPI.listKeys();
      state.keys = keys;
      state.loaded = true;
      state.error = null;
      state.fresh = firstLoad;
      const info = await AdminAPI.state().catch(() => null);
      if (info) state.info = info;
    } catch (err) {
      state.error = err.message;
      state.loaded = true;
      state.fresh = false;
    } finally {
      state.loading = false;
    }

    emit();
  }

  async function loadAccounts() {
    try {
      const accounts = await AdminAPI.listAccounts();
      set({ accounts });
    } catch (err) {
      set({ accounts: [] });
    }
  }

  return { get, subscribe, set, load, loadAccounts };
})();

window.Store = Store;
