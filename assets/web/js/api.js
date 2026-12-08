const AdminAPI = (() => {
  const TOKEN_KEY = 'tb_admin_key';

  function token() {
    return sessionStorage.getItem(TOKEN_KEY) || '';
  }

  function setToken(value) {
    if (value) sessionStorage.setItem(TOKEN_KEY, value);
    else sessionStorage.removeItem(TOKEN_KEY);
  }

  async function call(method, path, body) {
    const headers = {};
    if (body !== undefined) headers['Content-Type'] = 'application/json';
    if (token()) headers['X-Admin-Key'] = token();

    let res;
    try {
      res = await fetch(path, {
        method,
        headers,
        body: body === undefined ? undefined : JSON.stringify(body),
      });
    } catch (_) {
      const err = new Error('Cannot reach the bridge');
      err.code = 'network';
      throw err;
    }

    if (res.status === 401) {
      setToken('');
      const err = new Error('Admin key rejected');
      err.code = 'auth';
      throw err;
    }

    const text = await res.text();
    let data = null;
    if (text) {
      try { data = JSON.parse(text); } catch (_) { data = null; }
    }

    if (!res.ok) {
      const message =
        (data && data.error && data.error.message) || 'Request failed';
      const err = new Error(message);
      err.status = res.status;
      throw err;
    }

    return data;
  }

  function listKeys() {
    return call('GET', '/admin/keys').then((data) => (data && data.keys) || []);
  }

  function createKey(payload) {
    return call('POST', '/admin/keys', payload);
  }

  function deleteKey(id) {
    return call('DELETE', '/admin/keys/' + encodeURIComponent(id));
  }

  function setStatus(id, status) {
    return call('PUT', '/admin/keys/' + encodeURIComponent(id), { status });
  }

  function topup(id, tokens) {
    return call('POST', '/admin/keys/' + encodeURIComponent(id) + '/topup', { tokens });
  }

  function resetCounters(id) {
    return call('POST', '/admin/keys/' + encodeURIComponent(id) + '/reset');
  }

  function listLogs(q, limit, opts) {
    const params = new URLSearchParams();
    if (q) params.set('q', q);
    if (limit) params.set('limit', String(limit));
    const window = opts || {};
    if (window.range) params.set('range', window.range);
    if (window.from) params.set('from', String(window.from));
    if (window.to) params.set('to', String(window.to));
    const tail = params.toString();
    return call('GET', '/admin/logs' + (tail ? '?' + tail : ''));
  }

  function clearLogs() {
    return call('DELETE', '/admin/logs');
  }

  function state() {
    return call('GET', '/admin/state');
  }

  function listAccounts() {
    return call('GET', '/admin/accounts').then((data) => (data && data.accounts) || []);
  }

  function addCookie(cookie) {
    return call('POST', '/admin/accounts', { cookie });
  }

  function removeAccount(index) {
    return call('DELETE', '/admin/accounts/' + index);
  }

  function sendOtp(email) {
    return call('POST', '/admin/login/otp', { email });
  }

  function verifyOtp(email, otp) {
    return call('POST', '/admin/login/verify', { email, otp });
  }

  function oauthLink() {
    return call('POST', '/admin/login/oauth', {});
  }

  function oauthCode(link) {
    return call('POST', '/admin/login/code', { link });
  }

  function listDocs() {
    return call('GET', '/admin/docs').then((data) => (data && data.samples) || []);
  }

  function runDoc(id) {
    return call('POST', '/admin/docs/run', { id });
  }

  function bodyFromCurl(curl) {
    const hit = /-d\s+'([\s\S]*)'\s*$/.exec(curl || '');
    return hit ? hit[1] : '';
  }

  async function runLive(sample, key) {
    const path = sample.path || '';
    const headers = {};
    if (path.indexOf('/v1/messages') === 0) {
      headers['x-api-key'] = key;
      headers['anthropic-version'] = '2023-06-01';
    } else {
      headers['Authorization'] = 'Bearer ' + key;
    }
    const body = bodyFromCurl(sample.curl);
    if (body) headers['Content-Type'] = 'application/json';

    const ctrl = new AbortController();
    const timer = setTimeout(() => ctrl.abort(), 30000);
    const started = performance.now();
    let res;
    try {
      res = await fetch(path, {
        method: sample.method || 'GET',
        headers,
        body: body || undefined,
        signal: ctrl.signal,
      });
    } catch (err) {
      clearTimeout(timer);
      const e = new Error(err && err.name === 'AbortError' ? 'Timed out after 30s' : 'Cannot reach the bridge');
      e.code = 'network';
      throw e;
    }
    const text = await res.text();
    clearTimeout(timer);
    return { status: res.status, ms: Math.round(performance.now() - started), body: text };
  }

  return {
    token, setToken, call, listDocs, runDoc, runLive,
    listKeys, createKey, deleteKey, setStatus, topup, resetCounters,
    state, listLogs, clearLogs, listAccounts, addCookie, removeAccount,
    sendOtp, verifyOtp, oauthLink, oauthCode,
  };
})();

window.AdminAPI = AdminAPI;
