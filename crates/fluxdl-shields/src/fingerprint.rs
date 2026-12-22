/// Brave-inspired `document_start` anti-fingerprinting & farbling script.
/// Adds deterministic per-origin session noise to Canvas/Audio/WebGL APIs, signals GPC,
/// normalizes coarse hardware properties, and blocks beacon calls to known trackers.
pub const FINGERPRINT_GUARD_JS: &str = r#"(function() {
  'use strict';
  if (window.__fluxdlFpGuard) return;
  window.__fluxdlFpGuard = true;

  // Deterministic per-origin PRNG seed so each site sees a consistent but unlinkable value.
  const host = String(location.hostname || 'local');
  let seed = 2166136261;
  for (let i = 0; i < host.length; i++) {
    seed ^= host.charCodeAt(i);
    seed = Math.imul(seed, 16777619) >>> 0;
  }
  const farbleByte = (idx) => (((seed ^ (idx * 2654435761)) >>> 0) & 3) - 1;

  // 1) Signal Global Privacy Control (GPC) & Do Not Track.
  try {
    Object.defineProperty(navigator, 'globalPrivacyControl', { get: () => true, configurable: true });
    Object.defineProperty(navigator, 'doNotTrack', { get: () => '1', configurable: true });
  } catch (_) {}

  // 2) Coarse hardware entropy normalization (matches Brave Shields default bucketing).
  try {
    if (navigator.hardwareConcurrency && navigator.hardwareConcurrency > 4) {
      Object.defineProperty(navigator, 'hardwareConcurrency', { get: () => 4, configurable: true });
    }
    if ('deviceMemory' in navigator && navigator.deviceMemory > 4) {
      Object.defineProperty(navigator, 'deviceMemory', { get: () => 4, configurable: true });
    }
  } catch (_) {}

  // 3) Canvas 2D farbling (sub-visual ±1 jitter on sampled pixels).
  try {
    const origGetImageData = CanvasRenderingContext2D.prototype.getImageData;
    CanvasRenderingContext2D.prototype.getImageData = function(sx, sy, sw, sh) {
      const img = origGetImageData.apply(this, arguments);
      if (img && img.data && img.data.length >= 4 && sw * sh <= 1024 * 1024) {
        const d = img.data;
        const step = Math.max(4, Math.floor(d.length / 256) & ~3);
        for (let i = 0; i < d.length; i += step) {
          d[i] = Math.max(0, Math.min(255, d[i] + farbleByte(i)));
        }
      }
      return img;
    };
  } catch (_) {}

  // 4) WebGL unmasked vendor/renderer spoofing to prevent GPU fingerprinting.
  try {
    const patchWebGL = (proto) => {
      if (!proto || !proto.getParameter) return;
      const orig = proto.getParameter;
      proto.getParameter = function(param) {
        if (param === 37445) return 'Google Inc.'; // UNMASKED_VENDOR_WEBGL
        if (param === 37446) return 'ANGLE (Generic Privacy GPU)'; // UNMASKED_RENDERER_WEBGL
        return orig.apply(this, arguments);
      };
    };
    if (window.WebGLRenderingContext) patchWebGL(WebGLRenderingContext.prototype);
    if (window.WebGL2RenderingContext) patchWebGL(WebGL2RenderingContext.prototype);
  } catch (_) {}

  // 5) AudioBuffer sub-audible farbling.
  try {
    if (window.AudioBuffer && AudioBuffer.prototype.getChannelData) {
      const origAudio = AudioBuffer.prototype.getChannelData;
      AudioBuffer.prototype.getChannelData = function() {
        const buf = origAudio.apply(this, arguments);
        if (buf && buf.length > 0) {
          const step = Math.max(1, Math.floor(buf.length / 128));
          for (let i = 0; i < buf.length; i += step) {
            buf[i] = buf[i] + farbleByte(i) * 1e-7;
          }
        }
        return buf;
      };
    }
  } catch (_) {}

  // 6) Block navigator.sendBeacon to known ad/analytics endpoints.
  try {
    const origBeacon = navigator.sendBeacon?.bind(navigator);
    if (origBeacon) {
      navigator.sendBeacon = function(url, data) {
        const u = String(url || '').toLowerCase();
        if (
          u.includes('doubleclick') ||
          u.includes('google-analytics') ||
          u.includes('googletagmanager') ||
          u.includes('facebook.net') ||
          u.includes('googlesyndication')
        ) {
          return true;
        }
        return origBeacon(url, data);
      };
    }
  } catch (_) {}
})();"#;
