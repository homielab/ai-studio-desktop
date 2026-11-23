(() => {
  try {
    const barId = 'aistudio-find-bar';
    const inputId = 'aistudio-find-input';
    let bar = document.getElementById(barId);

    if (bar) {
      const input = document.getElementById(inputId);
      const show = bar.style.display === 'none';
      bar.style.display = show ? 'flex' : 'none';
      if (input) {
        if (show) {
          input.focus();
          input.select();
        } else {
          input.blur();
        }
      }
      return;
    }

    bar = document.createElement('div');
    bar.id = barId;
    Object.assign(bar.style, {
      position: 'fixed',
      top: '20px',
      right: '20px',
      zIndex: '2147483647',
      display: 'flex',
      alignItems: 'center',
      gap: '8px',
      backgroundColor: '#2b2b2b',
      padding: '10px',
      borderRadius: '8px',
      boxShadow: '0 4px 12px rgba(0,0,0,0.5)',
      border: '1px solid #555',
      fontFamily: 'system-ui, sans-serif',
    });

    const input = document.createElement('input');
    input.id = inputId;
    input.placeholder = 'Find...';
    Object.assign(input.style, {
      padding: '6px 8px',
      borderRadius: '4px',
      border: '1px solid #555',
      backgroundColor: '#1e1e1e',
      color: '#fff',
      outline: 'none',
      width: '180px',
      fontSize: '14px',
    });

    const closeBar = () => {
      bar.style.display = 'none';
      input.blur();
    };

    const btnGroup = document.createElement('div');
    Object.assign(btnGroup.style, { display: 'flex', gap: '4px' });

    const createBtn = (label, onClick) => {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.textContent = label;
      btn.onclick = onClick;
      Object.assign(btn.style, {
        background: 'transparent',
        border: '1px solid #444',
        color: '#ccc',
        cursor: 'pointer',
        padding: '4px 8px',
        borderRadius: '4px',
        fontSize: '12px',
        fontWeight: 'bold',
      });
      btn.onmouseover = () => { btn.style.background = '#444'; };
      btn.onmouseout = () => { btn.style.background = 'transparent'; };
      return btn;
    };

    const doSearch = (backwards) => {
      const val = input.value;
      if (!val) return;
      const found = window.find(val, false, backwards, true);
      if (!found) return;
      const selection = window.getSelection();
      if (!selection || selection.rangeCount === 0) return;
      const range = selection.getRangeAt(0);
      const el = range.startContainer.parentElement;
      if (!el) return;
      el.scrollIntoView({ behavior: 'smooth', block: 'center', inline: 'center' });
      const originalBg = el.style.backgroundColor;
      el.style.transition = 'background-color 0.3s';
      el.style.backgroundColor = 'rgba(255, 255, 0, 0.3)';
      setTimeout(() => {
        el.style.backgroundColor = originalBg;
      }, 500);
    };

    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        doSearch(e.shiftKey);
      } else if (e.key === 'Escape') {
        e.preventDefault();
        closeBar();
      }
    });

    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && bar.style.display !== 'none') {
        closeBar();
      }
    });

    btnGroup.appendChild(createBtn('▲', () => doSearch(true)));
    btnGroup.appendChild(createBtn('▼', () => doSearch(false)));

    const closeBtn = document.createElement('button');
    closeBtn.type = 'button';
    closeBtn.textContent = '✕';
    Object.assign(closeBtn.style, {
      background: 'transparent',
      border: 'none',
      color: '#888',
      cursor: 'pointer',
      marginLeft: '8px',
      fontSize: '16px',
    });
    closeBtn.onclick = closeBar;

    bar.appendChild(input);
    bar.appendChild(btnGroup);
    bar.appendChild(closeBtn);

    document.body.appendChild(bar);
    input.focus();
  } catch (e) {
    console.error('Find bar error:', e);
  }
})();
