// aMess Pro in-page features (self-contained IIFE, gated via window.__amessHasFeature).
// Strictly local: no telemetry, never reads or stores message bodies, never auto-sends.
(() => {
  if (window.top !== window || window.__amessProInstalled) return;
  window.__amessProInstalled = true;

  const invoke = (cmd, args) => window.__TAURI_INTERNALS__?.invoke?.(cmd, args);
  const hasFeature = (id) => Boolean(window.__amessHasFeature?.(id));
  const isMac = /Mac|iPhone|iPad/i.test(navigator.platform);
  const mod = (e) => (isMac ? e.metaKey : e.ctrlKey);

  // Centralized selectors relying on aMess/fMess marks (09-marks.js) for easy maintenance.
  const SEL = {
    composer: '[data-fmess-ui="composer"] [contenteditable="true"], [role="textbox"][contenteditable="true"]',
    chatHeader: '[data-fmess-ui="chat-header"]',
    chatListRow: '[role="grid"] [role="row"]',
    messageLog: '[role="log"]',
    details: '[data-fmess-ui="details"]',
  };

  function currentThreadId() {
    const m = /\/t\/([^/?#]+)/.exec(location.pathname);
    return m ? m[1] : null;
  }

  function currentChatName() {
    const header = document.querySelector(SEL.chatHeader);
    if (!header) return '';
    const el = header.querySelector('h1, h2, span[dir="auto"]');
    return el ? (el.textContent || '').trim() : '';
  }

  function expandSnippetTemplate(content, chatName) {
    return String(content || '').replace(/\{ten\}/g, (chatName || '').trim());
  }

  // -------------------------------------------------------------------------
  // Pro #3: Privacy Mode (Blur) — pure CSS/marks, never reads message content
  // -------------------------------------------------------------------------
  const BLUR_STYLE_ID = 'amess-privacy-blur-style';
  const BLUR_CSS = `
    html[data-amess-blur="1"]:not([data-amess-blur-reveal="1"]) ${SEL.chatListRow} span,
    html[data-amess-blur="1"]:not([data-amess-blur-reveal="1"]) ${SEL.chatListRow} img,
    html[data-amess-blur="1"]:not([data-amess-blur-reveal="1"]) ${SEL.chatHeader} span,
    html[data-amess-blur="1"]:not([data-amess-blur-reveal="1"]) ${SEL.chatHeader} img,
    html[data-amess-blur="1"]:not([data-amess-blur-reveal="1"]) ${SEL.messageLog} [dir="auto"],
    html[data-amess-blur="1"]:not([data-amess-blur-reveal="1"]) ${SEL.messageLog} img,
    html[data-amess-blur="1"]:not([data-amess-blur-reveal="1"]) ${SEL.details} span,
    html[data-amess-blur="1"]:not([data-amess-blur-reveal="1"]) ${SEL.details} img {
      filter: blur(8px) !important;
      transition: filter 120ms ease !important;
    }
    html[data-amess-blur="1"] ${SEL.chatListRow}:hover span,
    html[data-amess-blur="1"] ${SEL.chatListRow}:hover img,
    html[data-amess-blur="1"] ${SEL.chatHeader}:hover span,
    html[data-amess-blur="1"] ${SEL.chatHeader}:hover img,
    html[data-amess-blur="1"] ${SEL.messageLog} [dir="auto"]:hover,
    html[data-amess-blur="1"] ${SEL.messageLog} img:hover,
    html[data-amess-blur="1"] ${SEL.details}:hover span,
    html[data-amess-blur="1"] ${SEL.details}:hover img {
      filter: none !important;
    }
  `;

  let blurOn = Boolean(window.__fmessSettings?.privacyBlur && hasFeature('privacy_blur'));
  function applyBlur(on) {
    blurOn = Boolean(on && hasFeature('privacy_blur'));
    const root = document.documentElement;
    if (!root) return;
    if (blurOn) {
      root.setAttribute('data-amess-blur', '1');
      if (!document.getElementById(BLUR_STYLE_ID)) {
        const s = document.createElement('style');
        s.id = BLUR_STYLE_ID;
        s.textContent = BLUR_CSS;
        root.appendChild(s);
      }
    } else {
      root.removeAttribute('data-amess-blur');
      root.removeAttribute('data-amess-blur-reveal');
    }
  }
  setTimeout(() => applyBlur(blurOn), 200);

  // Hold Alt to temporarily reveal blurred items
  window.addEventListener('keydown', (e) => {
    if (e.key === 'Alt' && blurOn) document.documentElement?.setAttribute('data-amess-blur-reveal', '1');
  });
  window.addEventListener('keyup', (e) => {
    if (e.key === 'Alt') document.documentElement?.removeAttribute('data-amess-blur-reveal');
  });
  window.addEventListener('blur', () => document.documentElement?.removeAttribute('data-amess-blur-reveal'));

  // Wrap __fmessApplySettings so settings updates also sync Privacy Blur
  const origApply = window.__fmessApplySettings;
  if (typeof origApply === 'function') {
    window.__fmessApplySettings = (next) => {
      origApply(next);
      applyBlur(Boolean(next?.privacyBlur));
      refreshAccountBar();
    };
  }

  // -------------------------------------------------------------------------
  // Pro #1: Multi-Account Switcher Bar + Cmd/Ctrl+Alt+1..9
  // -------------------------------------------------------------------------
  let cachedAccounts = [];
  async function refreshAccountBar() {
    if (!hasFeature('multi_account')) {
      document.getElementById('amess-account-bar')?.remove();
      return;
    }
    try {
      const view = await invoke('list_accounts');
      cachedAccounts = view?.accounts || [];
      if (cachedAccounts.length <= 1) {
        document.getElementById('amess-account-bar')?.remove();
        return;
      }
      let bar = document.getElementById('amess-account-bar');
      if (!bar) {
        bar = document.createElement('div');
        bar.id = 'amess-account-bar';
        bar.style.cssText = 'position:fixed;bottom:12px;left:12px;z-index:99990;display:flex;gap:6px;padding:6px 8px;border-radius:12px;background:rgba(28,28,30,0.88);backdrop-filter:blur(10px);color:#fff;font:12px system-ui,sans-serif;box-shadow:0 4px 16px rgba(0,0,0,0.28);';
        document.body?.appendChild(bar);
      }
      bar.innerHTML = '';
      cachedAccounts.forEach((acct, idx) => {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.textContent = acct.unread > 0 ? `${acct.name} (${acct.unread})` : acct.name;
        const active = acct.id === view.activeId;
        btn.style.cssText = `border:0;border-radius:8px;padding:4px 9px;cursor:pointer;font:inherit;color:#fff;background:${active ? '#0084ff' : 'rgba(255,255,255,0.14)'};`;
        btn.title = `${acct.name} (${isMac ? '⌘⌥' : 'Ctrl+Alt+'}${idx + 1})`;
        btn.onclick = () => invoke('switch_account', { id: acct.id });
        bar.appendChild(btn);
      });
    } catch {}
  }
  setInterval(refreshAccountBar, 10000);
  setTimeout(refreshAccountBar, 1500);

  // -------------------------------------------------------------------------
  // Pro #4: Quick Reply Snippets (/trigger + Tab) — NEVER auto-sends
  // -------------------------------------------------------------------------
  let cachedSnippets = [];
  async function loadSnippets() {
    if (!hasFeature('snippets')) return [];
    try {
      cachedSnippets = (await invoke('list_snippets')) || [];
    } catch {
      cachedSnippets = [];
    }
    return cachedSnippets;
  }

  function insertIntoComposer(text) {
    const box = document.querySelector(SEL.composer);
    if (!box) return false;
    box.focus();
    document.execCommand('insertText', false, text);
    // Intentionally NEVER dispatches Enter — user always reviews and sends manually.
    return true;
  }

  document.addEventListener('keydown', async (e) => {
    if (e.key === 'Tab' && hasFeature('snippets')) {
      const box = document.querySelector(SEL.composer);
      if (!box || !box.contains(document.activeElement)) return;
      const sel = window.getSelection();
      const text = sel?.anchorNode?.textContent || '';
      const m = /(?:^|\s)\/([a-zA-Z0-9_-]{1,32})$/.exec(text.slice(0, sel?.anchorOffset || 0));
      if (!m) return;
      const list = cachedSnippets.length ? cachedSnippets : await loadSnippets();
      const match = list.find((s) => s.trigger.toLowerCase() === m[1].toLowerCase());
      if (!match) return;
      e.preventDefault();
      // Replace the typed `/trigger` with the expanded snippet text
      const range = document.createRange();
      const end = sel.anchorOffset;
      const start = end - (m[1].length + 1);
      range.setStart(sel.anchorNode, Math.max(0, start));
      range.setEnd(sel.anchorNode, end);
      sel.removeAllRanges();
      sel.addRange(range);
      document.execCommand('insertText', false, expandSnippetTemplate(match.content, currentChatName()));
    }
  }, true);

  // -------------------------------------------------------------------------
  // Pro #5: Per-Chat Reminders & Notes Modal (Cmd/Ctrl+Shift+R)
  // -------------------------------------------------------------------------
  async function openReminderModal() {
    if (!hasFeature('reminders')) return;
    const tid = currentThreadId();
    if (!tid) return;
    document.getElementById('amess-modal')?.remove();
    const existingNote = await invoke('get_chat_note', { threadId: tid }).catch(() => '');
    const modal = document.createElement('div');
    modal.id = 'amess-modal';
    modal.style.cssText = 'position:fixed;inset:0;z-index:99995;background:rgba(0,0,0,0.45);display:flex;align-items:center;justify-content:center;font:13.5px system-ui,sans-serif;';
    modal.innerHTML = `
      <div style="width:360px;background:#1e1e20;color:#f2f2f7;border-radius:14px;padding:18px;box-shadow:0 12px 40px rgba(0,0,0,0.4);">
        <div style="font-weight:600;font-size:15px;margin-bottom:10px;">Reminder &amp; Chat Note</div>
        <label style="display:block;font-size:12px;opacity:.8;margin-bottom:4px;">Private note (saved locally by chat ID)</label>
        <textarea id="amess-note-text" rows="3" style="width:100%;box-sizing:border-box;border-radius:8px;border:1px solid #444;background:#2c2c2e;color:#fff;padding:8px;font:inherit;"></textarea>
        <label style="display:block;font-size:12px;opacity:.8;margin:10px 0 4px;">Remind me in (minutes)</label>
        <div style="display:flex;gap:8px;">
          <input id="amess-rem-mins" type="number" min="1" value="60" style="width:90px;border-radius:8px;border:1px solid #444;background:#2c2c2e;color:#fff;padding:6px 8px;">
          <input id="amess-rem-msg" type="text" placeholder="Reply to this chat..." style="flex:1;border-radius:8px;border:1px solid #444;background:#2c2c2e;color:#fff;padding:6px 8px;">
        </div>
        <div style="display:flex;justify-content:flex-end;gap:8px;margin-top:14px;">
          <button id="amess-m-close" style="border:0;border-radius:8px;padding:7px 12px;background:#3a3a3c;color:#fff;cursor:pointer;">Close</button>
          <button id="amess-m-save" style="border:0;border-radius:8px;padding:7px 12px;background:#0084ff;color:#fff;cursor:pointer;font-weight:600;">Save</button>
        </div>
      </div>`;
    document.body.appendChild(modal);
    modal.querySelector('#amess-note-text').value = existingNote || '';
    modal.querySelector('#amess-m-close').onclick = () => modal.remove();
    modal.querySelector('#amess-m-save').onclick = async () => {
      const note = modal.querySelector('#amess-note-text').value;
      await invoke('set_chat_note', { threadId: tid, note }).catch(() => {});
      const mins = Number(modal.querySelector('#amess-rem-mins').value);
      const msg = modal.querySelector('#amess-rem-msg').value.trim();
      if (mins > 0 && msg) {
        await invoke('add_reminder', { threadId: tid, label: currentChatName() || tid, note: msg, delayMinutes: mins }).catch(() => {});
      }
      modal.remove();
    };
  }

  // -------------------------------------------------------------------------
  // Pro #7: Extended Command Palette (Cmd/Ctrl+Shift+P)
  // -------------------------------------------------------------------------
  async function openCommandPalette() {
    if (!hasFeature('command_palette')) return;
    document.getElementById('amess-cmd-palette')?.remove();
    const chats = [...document.querySelectorAll(SEL.chatListRow)].slice(0, 25).map((row) => {
      const label = (row.querySelector('span[dir="auto"]')?.textContent || '').trim();
      return label ? { type: 'chat', title: `Jump to: ${label}`, run: () => row.querySelector('a, [role="link"]')?.click() || row.click() } : null;
    }).filter(Boolean);
    const actions = [
      { type: 'cmd', title: `Toggle Privacy Blur (${isMac ? '⌘⇧B' : 'Ctrl+Shift+B'})`, run: () => applyBlur(!blurOn) },
      { type: 'cmd', title: 'Lock aMess Now', run: () => invoke('lock_now') },
      { type: 'cmd', title: `Chat Reminder & Note (${isMac ? '⌘⇧R' : 'Ctrl+Shift+R'})`, run: () => openReminderModal() },
      { type: 'cmd', title: `Annotate & Paste Image (${isMac ? '⌘⇧S' : 'Ctrl+Shift+S'})`, run: () => openAnnotator() },
      { type: 'cmd', title: 'Open Settings', run: () => invoke('open_settings') },
      ...cachedAccounts.map((a) => ({ type: 'acct', title: `Switch Account: ${a.name}`, run: () => invoke('switch_account', { id: a.id }) })),
      ...chats,
    ];
    const overlay = document.createElement('div');
    overlay.id = 'amess-cmd-palette';
    overlay.style.cssText = 'position:fixed;inset:0;z-index:99996;background:rgba(0,0,0,0.45);display:flex;align-items:flex-start;justify-content:center;padding-top:14vh;font:13.5px system-ui,sans-serif;';
    overlay.innerHTML = `
      <div style="width:460px;max-width:92vw;background:#1e1e20;color:#f2f2f7;border-radius:14px;overflow:hidden;box-shadow:0 16px 48px rgba(0,0,0,0.5);">
        <input id="amess-cmd-in" type="text" placeholder="Search chats, commands, accounts..." style="width:100%;box-sizing:border-box;padding:13px 16px;border:0;border-bottom:1px solid #333;background:transparent;color:#fff;font:14px inherit;outline:none;">
        <div id="amess-cmd-list" style="max-height:320px;overflow:auto;"></div>
      </div>`;
    document.body.appendChild(overlay);
    const input = overlay.querySelector('#amess-cmd-in');
    const listEl = overlay.querySelector('#amess-cmd-list');
    let selected = 0;
    let filtered = actions;
    function renderList() {
      const q = input.value.trim().toLowerCase();
      filtered = q ? actions.filter((a) => a.title.toLowerCase().includes(q)) : actions;
      selected = Math.min(selected, Math.max(0, filtered.length - 1));
      listEl.innerHTML = '';
      filtered.forEach((item, idx) => {
        const row = document.createElement('div');
        row.textContent = item.title;
        row.style.cssText = `padding:9px 16px;cursor:pointer;background:${idx === selected ? '#0084ff' : 'transparent'};`;
        row.onmouseenter = () => { selected = idx; renderList(); };
        row.onclick = () => { overlay.remove(); item.run(); };
        listEl.appendChild(row);
      });
    }
    input.addEventListener('input', () => { selected = 0; renderList(); });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') overlay.remove();
      else if (e.key === 'ArrowDown') { e.preventDefault(); selected = Math.min(filtered.length - 1, selected + 1); renderList(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); selected = Math.max(0, selected - 1); renderList(); }
      else if (e.key === 'Enter' && filtered[selected]) { e.preventDefault(); overlay.remove(); filtered[selected].run(); }
    });
    overlay.addEventListener('click', (e) => { if (e.target === overlay) overlay.remove(); });
    renderList();
    input.focus();
  }

  // -------------------------------------------------------------------------
  // Pro #8: Screenshot / Image Annotator (Pen, Arrow, Blur Region -> Paste)
  // -------------------------------------------------------------------------
  function openAnnotator() {
    if (!hasFeature('screen_capture')) return;
    document.getElementById('amess-annotator')?.remove();
    const wrap = document.createElement('div');
    wrap.id = 'amess-annotator';
    wrap.style.cssText = 'position:fixed;inset:0;z-index:99997;background:rgba(15,15,18,0.92);display:flex;flex-direction:column;align-items:center;justify-content:center;color:#fff;font:13px system-ui,sans-serif;gap:10px;';
    wrap.innerHTML = `
      <div style="display:flex;gap:8px;align-items:center;">
        <button data-tool="pen" style="padding:6px 10px;border-radius:8px;border:0;background:#0084ff;color:#fff;cursor:pointer;">Pen</button>
        <button data-tool="arrow" style="padding:6px 10px;border-radius:8px;border:0;background:#3a3a3c;color:#fff;cursor:pointer;">Arrow</button>
        <button data-tool="blur" style="padding:6px 10px;border-radius:8px;border:0;background:#3a3a3c;color:#fff;cursor:pointer;">Blur Box</button>
        <input id="amess-ann-file" type="file" accept="image/*" style="color:#ccc;">
        <button id="amess-ann-paste" style="padding:6px 12px;border-radius:8px;border:0;background:#28a745;color:#fff;cursor:pointer;font-weight:600;">Paste to Chat</button>
        <button id="amess-ann-close" style="padding:6px 10px;border-radius:8px;border:0;background:#555;color:#fff;cursor:pointer;">Close</button>
      </div>
      <canvas id="amess-ann-canvas" width="720" height="440" style="background:#222;border-radius:10px;max-width:90vw;max-height:75vh;cursor:crosshair;"></canvas>`;
    document.body.appendChild(wrap);
    const canvas = wrap.querySelector('#amess-ann-canvas');
    const ctx = canvas.getContext('2d');
    let tool = 'pen';
    let drawing = false;
    let sx = 0, sy = 0;
    wrap.querySelectorAll('[data-tool]').forEach((b) => {
      b.onclick = () => {
        tool = b.dataset.tool;
        wrap.querySelectorAll('[data-tool]').forEach((x) => { x.style.background = x === b ? '#0084ff' : '#3a3a3c'; });
      };
    });
    wrap.querySelector('#amess-ann-file').onchange = (ev) => {
      const f = ev.target.files?.[0];
      if (!f) return;
      const img = new Image();
      img.onload = () => { canvas.width = Math.min(img.width, 1200); canvas.height = Math.round(img.height * (canvas.width / img.width)); ctx.drawImage(img, 0, 0, canvas.width, canvas.height); };
      img.src = URL.createObjectURL(f);
    };
    const pos = (ev) => { const r = canvas.getBoundingClientRect(); return [(ev.clientX - r.left) * (canvas.width / r.width), (ev.clientY - r.top) * (canvas.height / r.height)]; };
    canvas.onmousedown = (ev) => { drawing = true; [sx, sy] = pos(ev); if (tool === 'pen') { ctx.beginPath(); ctx.moveTo(sx, sy); ctx.strokeStyle = '#ff3b30'; ctx.lineWidth = 4; ctx.lineCap = 'round'; } };
    canvas.onmousemove = (ev) => { if (!drawing || tool !== 'pen') return; const [x, y] = pos(ev); ctx.lineTo(x, y); ctx.stroke(); };
    canvas.onmouseup = (ev) => {
      if (!drawing) return;
      drawing = false;
      const [x, y] = pos(ev);
      if (tool === 'arrow') {
        ctx.strokeStyle = '#ff3b30'; ctx.lineWidth = 4; ctx.beginPath(); ctx.moveTo(sx, sy); ctx.lineTo(x, y); ctx.stroke();
        const a = Math.atan2(y - sy, x - sx);
        ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(x - 16 * Math.cos(a - 0.5), y - 16 * Math.sin(a - 0.5)); ctx.lineTo(x - 16 * Math.cos(a + 0.5), y - 16 * Math.sin(a + 0.5)); ctx.closePath(); ctx.fillStyle = '#ff3b30'; ctx.fill();
      } else if (tool === 'blur') {
        const bx = Math.min(sx, x), by = Math.min(sy, y), bw = Math.abs(x - sx), bh = Math.abs(y - sy);
        if (bw > 4 && bh > 4) { ctx.fillStyle = 'rgba(30,30,34,0.92)'; ctx.fillRect(bx, by, bw, bh); }
      }
    };
    wrap.querySelector('#amess-ann-close').onclick = () => wrap.remove();
    wrap.querySelector('#amess-ann-paste').onclick = () => {
      canvas.toBlob((blob) => {
        if (!blob) return;
        const file = new File([blob], 'amess-annotation.png', { type: 'image/png' });
        const dt = new DataTransfer();
        dt.items.add(file);
        const box = document.querySelector(SEL.composer);
        if (box) {
          box.focus();
          box.dispatchEvent(new ClipboardEvent('paste', { clipboardData: dt, bubbles: true, cancelable: true }));
        }
        wrap.remove();
      }, 'image/png');
    };
  }

  // Global Pro keyboard shortcuts inside the page
  window.addEventListener('keydown', (e) => {
    if (mod(e) && e.shiftKey && e.key.toLowerCase() === 'b' && hasFeature('privacy_blur')) {
      e.preventDefault(); applyBlur(!blurOn);
    } else if (mod(e) && e.shiftKey && e.key.toLowerCase() === 'r' && hasFeature('reminders')) {
      e.preventDefault(); openReminderModal();
    } else if (mod(e) && e.shiftKey && e.key.toLowerCase() === 'p' && hasFeature('command_palette')) {
      e.preventDefault(); openCommandPalette();
    } else if (mod(e) && e.shiftKey && e.key.toLowerCase() === 's' && hasFeature('screen_capture')) {
      e.preventDefault(); openAnnotator();
    } else if (mod(e) && e.altKey && /^[1-9]$/.test(e.key) && hasFeature('multi_account')) {
      const target = cachedAccounts[Number(e.key) - 1];
      if (target) { e.preventDefault(); invoke('switch_account', { id: target.id }); }
    }
  }, true);

  // Expose testable helpers on window for tests/pro-features.mjs
  window.__amessProHelpers = { expandSnippetTemplate, currentThreadId, applyBlur };
})();
