(() => {
  const now = Math.floor(Date.now() / 1000);

  let keys = [
    {
      id: 'key_7f3a91c2',
      name: 'laptop',
      secret_masked: 'sk-...9f2c',
      status: 'active',
      rpm: 60,
      quota: { tokens: 5000000, used_tokens: 1872400, requests: 20000, used_requests: 8412, reset: 'monthly' },
    },
    {
      id: 'key_c18be440',
      name: 'desktop',
      secret_masked: 'sk-...41aa',
      status: 'active',
      rpm: 120,
      quota: { tokens: 10000000, used_tokens: 9431800, requests: 50000, used_requests: 31204, reset: 'monthly' },
    },
    {
      id: 'key_2d90ff17',
      name: 'phone',
      secret_masked: 'sk-...7b03',
      status: 'active',
      rpm: 0,
      quota: { tokens: 0, used_tokens: 412300, requests: 5000, used_requests: 1280, reset: 'daily' },
    },
    {
      id: 'key_91ac3e58',
      name: 'old-laptop',
      secret_masked: 'sk-...5d71',
      status: 'revoked',
      rpm: 60,
      quota: { tokens: 2000000, used_tokens: 2000000, requests: 10000, used_requests: 10000, reset: 'none' },
    },
  ];

  let accounts = [
    { index: 0, label: 'mira@gmail.com', uid: '1187443902', cooling: false, proxy: false },
    { index: 1, label: 'studio@today.ai', uid: '2290117743', cooling: false, proxy: true },
    { index: 2, label: 'backup@today.ai', uid: '3301882244', cooling: true, proxy: false },
  ];

  const routes = ['/v1/chat/completions', '/v1/messages', '/v1/models', '/v1/chat/completions'];
  const models = ['today-4o', 'today-4o-mini', 'today-reason'];
  const keyNames = ['laptop', 'desktop', 'phone'];

  let logs = Array.from({ length: 34 }, (_, i) => {
    const r = routes[i % routes.length];
    const bad = i === 5 || i === 17;
    return {
      at: now - i * 137 - 12,
      key: keyNames[i % keyNames.length],
      route: r,
      model: r === '/v1/models' ? '-' : models[i % models.length],
      status: bad ? 529 : r === '/v1/models' ? 200 : 200,
      mode: r === '/v1/models' ? 'json' : 'stream',
      tokens: r === '/v1/models' ? 0 : 320 + ((i * 977) % 4200),
      ms: 180 + ((i * 431) % 2400),
      ip: '10.0.' + (i % 6) + '.' + (20 + (i % 40)),
      ua: 'today-client/2.4.1',
    };
  });

  const docs = [
    {
      id: 'models',
      title: 'List models',
      method: 'GET',
      path: '/v1/models',
      note: 'Returns every model the current account can reach. Cached for a minute.',
      curl: 'curl http://127.0.0.1:8787/v1/models \\\n  -H "Authorization: Bearer sk-...9f2c"',
      response: '{\n  "object": "list",\n  "data": [\n    { "id": "today-4o", "object": "model" },\n    { "id": "today-4o-mini", "object": "model" },\n    { "id": "today-reason", "object": "model" }\n  ]\n}',
    },
    {
      id: 'chat',
      title: 'OpenAI chat',
      method: 'POST',
      path: '/v1/chat/completions',
      note: 'Drop in route for any OpenAI client. Streaming and tool calls pass straight through.',
      curl: 'curl http://127.0.0.1:8787/v1/chat/completions \\\n  -H "Authorization: Bearer sk-...9f2c" \\\n  -H "Content-Type: application/json" \\\n  -d \'{\n    "model": "today-4o",\n    "stream": true,\n    "messages": [{ "role": "user", "content": "hello" }]\n  }\'',
      response: 'data: {"choices":[{"delta":{"content":"Hello"}}]}\n\ndata: {"choices":[{"delta":{"content":" there"}}]}\n\ndata: [DONE]',
    },
    {
      id: 'messages',
      title: 'Anthropic messages',
      method: 'POST',
      path: '/v1/messages',
      note: 'Same pool, Anthropic shape. Use the x-api-key header instead of a bearer token.',
      curl: 'curl http://127.0.0.1:8787/v1/messages \\\n  -H "x-api-key: sk-...9f2c" \\\n  -H "anthropic-version: 2023-06-01" \\\n  -H "Content-Type: application/json" \\\n  -d \'{\n    "model": "today-4o",\n    "max_tokens": 512,\n    "messages": [{ "role": "user", "content": "hello" }]\n  }\'',
      response: '{\n  "id": "msg_01H8",\n  "type": "message",\n  "role": "assistant",\n  "content": [{ "type": "text", "text": "Hello there" }]\n}',
    },
  ];

  const reply =
    'The bridge is up and routing through the pool. Right now three sessions are loaded, two of them usable, ' +
    'and the desktop key is close to its monthly ceiling. If you want a cleaner split, give the phone key its own ' +
    'daily window so a burst on mobile never eats the desktop budget.';

  function json(body, status) {
    return new Response(JSON.stringify(body), {
      status: status || 200,
      headers: { 'Content-Type': 'application/json' },
    });
  }

  function findKey(id) {
    return keys.filter((k) => k.id === id)[0];
  }

  function delay(ms) {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  async function streamChat() {
    const words = reply.split(' ');
    const encoder = new TextEncoder();
    return new Response(
      new ReadableStream({
        async start(controller) {
          await delay(420);
          for (let i = 0; i < words.length; i++) {
            const frame = { choices: [{ delta: { content: (i ? ' ' : '') + words[i] } }] };
            controller.enqueue(encoder.encode('data: ' + JSON.stringify(frame) + '\n\n'));
            await delay(38 + Math.random() * 46);
          }
          controller.enqueue(encoder.encode('data: [DONE]\n\n'));
          controller.close();
        },
      }),
      { status: 200, headers: { 'Content-Type': 'text/event-stream' } }
    );
  }

  const real = window.fetch.bind(window);

  window.fetch = async (input, init) => {
    const url = typeof input === 'string' ? input : input.url;
    if (url.indexOf('/admin') !== 0) return real(input, init);
    const method = ((init && init.method) || 'GET').toUpperCase();
    const path = url.split('?')[0];
    let body = {};
    if (init && init.body) {
      try { body = JSON.parse(init.body); } catch (_) { body = {}; }
    }
    await delay(90 + Math.random() * 160);

    if (path === '/admin/keys' && method === 'GET') return json({ keys });
    if (path === '/admin/keys' && method === 'POST') {
      const secret = 'sk-tb-' + Math.random().toString(36).slice(2, 10) + Math.random().toString(36).slice(2, 10);
      const key = {
        id: 'key_' + Math.random().toString(16).slice(2, 10),
        name: body.name,
        secret_masked: 'sk-...' + secret.slice(-4),
        status: 'active',
        rpm: body.rpm || 0,
        quota: {
          tokens: Number(String(body.tokens || '').replace(/[^0-9]/g, '')) || 0,
          used_tokens: 0,
          requests: Number(String(body.requests || '').replace(/[^0-9]/g, '')) || 0,
          used_requests: 0,
          reset: body.reset || 'none',
        },
      };
      keys = [key].concat(keys);
      return json({ key, secret });
    }
    if (path === '/admin/state') {
      return json({
        build: '1042',
        version: '2.4.1',
        plan: 'pro',
        accounts: accounts.length,
        usable: accounts.filter((a) => !a.cooling).length,
        models,
      });
    }
    if (path === '/admin/models') return json({ models });
    if (path === '/admin/logs' && method === 'GET') {
      const q = (url.split('q=')[1] || '').split('&')[0];
      const term = decodeURIComponent(q.replace(/\+/g, ' ')).toLowerCase();
      const list = term
        ? logs.filter((e) =>
            (e.key + e.route + e.model + e.ip).toLowerCase().indexOf(term) >= 0)
        : logs;
      return json({ logs: list, total: logs.length });
    }
    if (path === '/admin/logs' && method === 'DELETE') {
      logs = [];
      return json({ ok: true });
    }
    if (path === '/admin/accounts' && method === 'GET') return json({ accounts });
    if (path === '/admin/accounts' && method === 'DELETE') {
      const index = Number(path.split('/').pop());
      accounts = accounts.filter((a) => a.index !== index);
      return json({ ok: true });
    }
    if (path === '/admin/login/otp') return json({ ok: true });
    if (path === '/admin/login/verify') {
      const item = { index: accounts.length, label: body.email, uid: '4401228890', cooling: false, proxy: false };
      accounts = accounts.concat([item]);
      return json({ label: item.label });
    }
    if (path === '/admin/login/oauth') {
      return json({ link: 'https://accounts.google.com/o/oauth2/v2/auth?client_id=today&redirect_uri=today-connector://auth/callback&scope=email' });
    }
    if (path === '/admin/login/code') {
      const item = { index: accounts.length, label: 'new@today.ai', uid: '5510223311', cooling: false, proxy: false };
      accounts = accounts.concat([item]);
      return json({ label: item.label });
    }
    if (path === '/admin/docs') return json({ samples: docs });
    if (path === '/admin/docs/run') {
      const hit = docs.filter((d) => d.id === body.id)[0] || docs[0];
      return json({ status: 200, ms: 240 + Math.round(Math.random() * 400), body: hit.response });
    }
    if (path === '/admin/chat') return streamChat();
    if (path.indexOf('/admin/keys/') === 0) {
      const rest = path.slice('/admin/keys/'.length).split('/');
      const key = findKey(rest[0]);
      if (!key) return json({ error: { message: 'No such key' } }, 404);
      if (method === 'DELETE') {
        keys = keys.filter((k) => k.id !== key.id);
        return json({ ok: true });
      }
      if (method === 'PUT') {
        key.status = body.status || key.status;
        return json({ key });
      }
      if (rest[1] === 'topup') {
        key.quota.tokens += Number(String(body.tokens || '').replace(/[^0-9]/g, '')) || 0;
        return json({ key });
      }
      if (rest[1] === 'reset') {
        key.quota.used_tokens = 0;
        key.quota.used_requests = 0;
        return json({ key });
      }
    }
    return json({ error: { message: 'Not found' } }, 404);
  };

  sessionStorage.setItem('tb_admin_key', 'demo');
})();
