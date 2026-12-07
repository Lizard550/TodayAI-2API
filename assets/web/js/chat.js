const ChatPage = (() => {
  const state = { model: '', models: [], turns: [], files: [], busy: false, abort: null };

  function bubble(role, text, meta) {
    const tag = role === 'user' ? 'You' : 'Assistant';
    return (
      '<div class="msg msg-' + role + (meta === 'failed' ? ' msg-err' : '') + '">' +
        '<div class="msg-top"><span class="msg-who">' + tag + '</span>' +
        (meta ? '<span class="msg-meta">' + UI.esc(meta) + '</span>' : '') +
        '</div>' +
        '<div class="msg-body">' + UI.esc(text) + '</div>' +
      '</div>'
    );
  }

  function shell() {
    return (
      '<header class="topbar"><div><h1>Chat</h1>' +
      '<p class="sub">Talk to the bridge the way your client does. Same accounts, same models, same limits.</p></div>' +
      '<div class="row" style="gap:8px">' +
        '<select class="input" id="ch-model" aria-label="Model"></select>' +
        '<button class="btn" id="ch-clear">New chat</button>' +
      '</div></header>' +
      '<div class="chat-wrap">' +
        '<div class="chat-log" id="ch-log"><p class="sub chat-empty">No messages yet. Pick a model and say something.</p></div>' +
        '<div class="chat-dock">' +
          '<div class="chat-files" id="ch-files"></div>' +
          '<div class="chat-input">' +
            '<button class="btn btn-icon" id="ch-attach" title="Attach a text file">' + UI.icon('paperclip') + '</button>' +
            '<input type="file" id="ch-file" multiple hidden >' +
            '<textarea class="input" id="ch-text" rows="1" placeholder="Message the bridge"></textarea>' +
            '<button class="btn btn-primary btn-icon" id="ch-send" title="Send">' + UI.icon('send') + '</button>' +
          '</div>' +
          '<div class="chat-hint" id="ch-hint">Enter sends, Shift and Enter makes a new line.</div>' +
        '</div>' +
      '</div>'
    );
  }

  function paint() {
    const log = document.getElementById('ch-log');
    if (!log) return;
    if (!state.turns.length) {
      log.innerHTML = '<p class="sub chat-empty">No messages yet. Pick a model and say something.</p>';
      return;
    }
    log.innerHTML = state.turns
      .map((turn) => bubble(turn.role, turn.content, turn.meta))
      .join('');
    log.scrollTop = log.scrollHeight;
  }

  function paintFiles() {
    const box = document.getElementById('ch-files');
    if (!box) return;
    box.innerHTML = state.files
      .map((file, index) => '<span class="chip">' + UI.esc(file.name) +
        ' <button class="chip-x" data-file="' + index + '">x</button></span>')
      .join('');
  }

  function modelList() {
    const pick = document.getElementById('ch-model');
    if (!pick) return;
    pick.innerHTML = state.models
      .map((id) => '<option value="' + UI.esc(id) + '">' + UI.esc(id) + '</option>')
      .join('');
    if (state.model) pick.value = state.model;
  }

  function parts(text) {
    const blocks = [{ type: 'text', text: text }];
    state.files.forEach((file) => {
      if (String(file.mime).indexOf('image/') === 0) {
        blocks.push({ type: 'image_url', image_url: { url: file.data } });
      } else {
        blocks.push({ type: 'file', file: { filename: file.name, file_data: file.data } });
      }
    });
    return blocks;
  }

  function payload(history, text) {
    return history
      .map((turn) => ({ role: turn.role, content: turn.content }))
      .concat([{ role: 'user', content: parts(text) }]);
  }

  async function send() {
    if (state.busy) return;
    const area = document.getElementById('ch-text');
    const text = area.value.trim();
    if (!text) return;
    area.value = '';
    const history = state.turns.map((turn) => ({ role: turn.role, content: turn.content }));
    const names = state.files.map((file) => file.name).join(', ');
    const shown = names ? text + '\n(' + names + ')' : text;
    state.turns.push({ role: 'user', content: shown });
    paint();
    const seat = { role: 'assistant', content: '', meta: '' };
    state.turns.push(seat);
    paint();
    const log = document.getElementById('ch-log');
    const node = log.lastElementChild.querySelector('.msg-body');
    const who = log.lastElementChild.querySelector('.msg-meta');
    state.busy = true;
    const started = Date.now();
    state.abort = new AbortController();
    try {
      const res = await fetch('/admin/chat', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', 'X-Admin-Key': AdminAPI.token() },
        signal: state.abort.signal,
        body: JSON.stringify({ model: state.model, stream: true, messages: payload(history, text) }),
      });
      if (!res.ok || !res.body) {
        const info = await res.text();
        throw new Error(info || ('status ' + res.status));
      }
      const reader = res.body.getReader();
      const decoder = new TextDecoder();
      let buffer = '';
      while (true) {
        const step = await reader.read();
        if (step.done) break;
        buffer += decoder.decode(step.value, { stream: true });
        const parts = buffer.split(String.fromCharCode(10));
        buffer = parts.pop();
        for (const line of parts) {
          const trim = line.trim();
          if (!trim.startsWith('data:')) continue;
          const chunk = trim.slice(5).trim();
          if (!chunk || chunk === '[DONE]') continue;
          let frame = null;
          try { frame = JSON.parse(chunk); } catch (_) { continue; }
          if (frame.error) {
            seat.content = (frame.error && frame.error.message) || String(frame.error);
            seat.meta = 'failed';
            node.textContent = seat.content;
            node.parentNode.classList.add('msg-err');
            continue;
          }
          const delta = frame.choices && frame.choices[0] && frame.choices[0].delta;
          if (delta && delta.content) {
            seat.content += delta.content;
            node.textContent = seat.content;
            log.scrollTop = log.scrollHeight;
          }
        }
      }
      if (!seat.content && seat.meta !== 'failed') {
        seat.content = 'the model returned an empty answer';
      }
      seat.meta = seat.meta === 'failed' ? 'failed' : Math.round((Date.now() - started) / 100) / 10 + 's';
      state.files = [];
      paintFiles();
    } catch (err) {
      if (err.name !== 'AbortError') {
        let note = err.message || 'the request failed';
        try {
          const parsed = JSON.parse(note);
          note = (parsed.error && (parsed.error.message || parsed.error)) || note;
        } catch (_) {}
        seat.content = seat.content || note;
        seat.meta = 'failed';
      }
    } finally {
      state.busy = false;
      state.abort = null;
      if (who) who.textContent = seat.meta;
      paint();
    }
  }

  function readFile(file, done) {
    if (file.size > 20 * 1024 * 1024) {
      UI.toast('That file is larger than 20 MB', 'err');
      return;
    }
    const reader = new FileReader();
    reader.onload = () => done({ name: file.name, mime: file.type || 'application/octet-stream', data: String(reader.result) });
    reader.onerror = () => UI.toast('The file could not be read', 'err');
    reader.readAsDataURL(file);
  }

  function render(main) {
    main.innerHTML = shell();
    const area = document.getElementById('ch-text');
    const pick = document.getElementById('ch-model');
    const files = document.getElementById('ch-file');

    pick.addEventListener('change', () => { state.model = pick.value; });
    document.getElementById('ch-clear').addEventListener('click', () => {
      state.turns = [];
      paint();
    });
    document.getElementById('ch-attach').addEventListener('click', () => files.click());
    files.addEventListener('change', () => {
      Array.from(files.files).forEach((file) => readFile(file, (item) => {
        state.files.push(item);
        paintFiles();
      }));
      files.value = '';
    });
    document.getElementById('ch-files').addEventListener('click', (event) => {
      const hit = event.target.closest('[data-file]');
      if (!hit) return;
      state.files.splice(Number(hit.getAttribute('data-file')), 1);
      paintFiles();
    });
    document.getElementById('ch-send').addEventListener('click', send);
    area.addEventListener('keydown', (event) => {
      if (event.key === 'Enter' && !event.shiftKey) {
        event.preventDefault();
        send();
      }
    });
    area.addEventListener('input', () => {
      area.style.height = 'auto';
      area.style.height = Math.min(area.scrollHeight, 200) + 'px';
    });

    if (!state.models.length) {
      AdminAPI.call('GET', '/admin/models')
        .then((data) => {
          state.models = (data && data.models) || [];
          if (!state.models.length) return;
          if (!state.model || state.models.indexOf(state.model) < 0) state.model = state.models[0];
          modelList();
        })
        .catch((err) => UI.toast(err.message, 'err'));
    } else {
      modelList();
    }
    paint();
  }

  return { render };
})();

window.ChatPage = ChatPage;
