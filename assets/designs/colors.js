(function () {
  const panel = document.querySelector('.colors');
  const mode = panel.querySelector('input[name=color_mode]');
  const choices = [...panel.querySelectorAll('.tone')];
  const fields = [...panel.querySelectorAll('.color-editor')].map(e => ({
    picker: e.querySelector('input[type=color]'), hex: e.querySelector('input[type=text]')
  }));
  function render() {
    const values = fields.map(f => f.picker.value);
    const current = mode.value === 'auto' ? '' : values.join(' ');
    choices.forEach(b => b.setAttribute('aria-pressed', b.dataset.colors === current ? 'true' : 'false'));
    const [accent, bars, start] = values;
    panel.style.setProperty('--swatch', accent);
    panel.style.setProperty('--bars', bars);
    panel.style.setProperty('--start', start);
    const rgb = start.slice(1).match(/../g).map(x => parseInt(x, 16) / 255);
    const lum = rgb.map(x => x <= .04045 ? x/12.92 : Math.pow((x+.055)/1.055, 2.4));
    const bg = .2126*lum[0] + .7152*lum[1] + .0722*lum[2];
    panel.style.setProperty('--ink', bg > .179 ? '#000' : '#fff');
  }
  function apply(raw) {
    mode.value = raw ? 'custom' : 'auto';
    const id = document.querySelector('input[name=design]:checked').value;
    (raw || panel.dataset[id]).split(' ').forEach((value,i) => {
      fields[i].picker.value = fields[i].hex.value = value;
    });
    render();
  }
  fields.forEach(({picker,hex}) => {
    picker.addEventListener('input', () => {
      mode.value = 'custom';
      hex.value = picker.value;
      render();
    });
    hex.addEventListener('input', () => {
      if (/^#?[A-Fa-f0-9]{6}$/.test(hex.value)) {
        mode.value = 'custom';
        if (!hex.value.startsWith('#')) hex.value = '#' + hex.value;
        picker.value = hex.value;
        render();
      }
    });
    hex.addEventListener('invalid', () => {
      const search = document.getElementById('settings-search');
      search.value = '';
      search.dispatchEvent(new Event('input'));
    });
  });
  choices.forEach(b => b.addEventListener('click', () => apply(b.dataset.colors)));
  document.querySelectorAll('input[name=design]').forEach(r => r.addEventListener('change', () => {
    if (mode.value === 'auto') apply('');
  }));
  render();
})();
