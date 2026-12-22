// Isolated world, main frame only. The page never receives file-system paths.
(() => {
    const origin = __ORIGIN__;
    const here = location.href;
    const clientX = __X__, clientY = __Y__;
    const current = () => location.origin === origin && location.href === here && !document.hidden;
    if (!current()) return;
    const target = document.elementFromPoint(clientX, clientY);
    if (!target || target.closest('iframe,object,embed')) return;
    const picker = document.createElement('input');
    picker.type = 'file';
    picker.multiple = true;
    picker.accept = '__MARK__';
    // Keep the detached input alive until WebKit replies. It never enters the DOM.
    globalThis.currentPicker = picker;
    const clear = () => {
        if (globalThis.currentPicker === picker) delete globalThis.currentPicker;
        picker.onchange = picker.oncancel = null;
    };
    picker.oncancel = clear;
    picker.onchange = () => {
        if (globalThis.currentPicker !== picker) return;
        clear();
        if (!current() || !target.isConnected || !picker.files.length) return;
        const input = target.closest('input[type="file"]') || target.closest('label')?.control;
        const data = new DataTransfer();
        for (const f of picker.files) data.items.add(f);
        if (input?.type === 'file') {
            if (input.disabled || input.webkitdirectory || (!input.multiple && data.files.length > 1)) return;
            input.files = data.files;
            for (const k of ['input', 'change']) input.dispatchEvent(new Event(k, {bubbles:true, composed:true}));
            return;
        }
        const init = {clientX, clientY, bubbles:true, cancelable:true, composed:true, dataTransfer:data};
        target.dispatchEvent(new DragEvent('dragenter', init));
        // Let chat editors mount their drop area before dispatching the drop.
        requestAnimationFrame(() => {
            if (!current()) return;
            const zone = document.elementFromPoint(clientX, clientY);
            if (!zone || zone.closest('iframe,object,embed')) return;
            zone.dispatchEvent(new DragEvent('dragover', init));
            if (current() && zone.isConnected) zone.dispatchEvent(new DragEvent('drop', init));
        });
    };
    picker.click();
})();
