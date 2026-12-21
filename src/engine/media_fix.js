(() => {
  if (window.__poeziMediaFix) return;
  window.__poeziMediaFix = true;
  const vp9 = /vp0?9/i;
  const av1 = /av0?1/i;
  const blockAv1 = __BLOCK_AV1__;
  const canPlayType = HTMLMediaElement.prototype.canPlayType;
  HTMLMediaElement.prototype.canPlayType = function (type) {
    const t = String(type);
    return vp9.test(t) || (blockAv1 && av1.test(t)) ? '' : canPlayType.call(this, type);
  };
  if (blockAv1 && window.MediaSource && MediaSource.isTypeSupported) {
    const isTypeSupported = MediaSource.isTypeSupported.bind(MediaSource);
    MediaSource.isTypeSupported = (type) => (av1.test(String(type)) ? false : isTypeSupported(type));
  }
  const isWebm = (url) => /\.webm($|[?#])/i.test(url || '');
  const watched = new WeakMap();
  const cancel = ({ target }) => {
    if (watched.has(target)) {
      clearTimeout(watched.get(target));
      watched.delete(target);
    }
  };
  // Only watch a WebM that is actually waiting for data. Media events do
  // not bubble, so listen during capture, including for dynamically added video.
  const watch = ({ target: video }) => {
    if (!(video instanceof HTMLVideoElement) || watched.has(video) || video.paused || video.ended) return;
    const src = video.currentSrc;
    if (!isWebm(src) || video.readyState > 2) return;
    const time = video.currentTime;
    watched.set(video, setTimeout(() => {
      watched.delete(video);
      if (!video.isConnected || video.paused || video.ended || video.currentSrc !== src || video.readyState > 2) return;
      if (video.currentTime !== time) return watch({ target: video });
      const fallback = Array.from(video.querySelectorAll('source')).find((s) => s.src && !isWebm(s.src) && !/webm/i.test(s.type || ''));
      if (!fallback) return;
      video.addEventListener('loadedmetadata', () => {
        if (time > 0) video.currentTime = time;
        video.play().catch(() => {});
      }, { once: true });
      video.src = fallback.src;
      video.load();
    }, 3000));
  };
  for (const event of ['play', 'waiting', 'stalled', 'loadedmetadata']) document.addEventListener(event, watch, true);
  for (const event of ['playing', 'pause', 'ended', 'emptied']) document.addEventListener(event, cancel, true);
})();
