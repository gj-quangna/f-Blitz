tailwind.config = {
  theme: {
    extend: {
      fontFamily: {
        sans: ['Inter', '-apple-system', 'BlinkMacSystemFont', 'Segoe UI', 'Roboto', 'sans-serif'],
        mono: ['"JetBrains Mono"', 'ui-monospace', 'SFMono-Regular', 'Menlo', 'monospace'],
      },
      colors: {
        spot: {
          void: '#0b0c10',
          black: '#12141a',
          elevated: '#171922',
          highlight: '#202430',
          muted: '#9aa7bc',
          faint: '#7b89a0',
          green: '#22c55e',
          bright: '#4ade80',
          dim: '#16a34a',
        }
      }
    }
  }
};

(function () {
  function formatStars(n) {
    if (n >= 1000) return (n / 1000).toFixed(1).replace(/\.0$/, '') + 'k';
    return String(n);
  }

  function applyStars(count) {
    if (typeof count !== 'number' || Number.isNaN(count)) return;
    var text = formatStars(count);
    document.querySelectorAll('[data-gh-stars]').forEach(function (el) {
      var target = el.querySelector('[data-gh-stars-count]') || el;
      target.textContent = text;
      el.classList.remove('hidden');
      el.classList.add('inline-flex');
    });
  }

  function loadBlitzStars() {
    var cacheKey = 'blitz_gh_stars';
    try {
      var cached = JSON.parse(sessionStorage.getItem(cacheKey) || 'null');
      if (cached && Date.now() - cached.ts < 600000) {
        applyStars(cached.count);
        return;
      }
    } catch (_) {}

    fetch('https://api.github.com/repos/h3ma209/Blitz', {
      headers: { Accept: 'application/vnd.github+json' }
    })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (data) {
        if (!data || typeof data.stargazers_count !== 'number') return;
        applyStars(data.stargazers_count);
        try {
          sessionStorage.setItem(cacheKey, JSON.stringify({ count: data.stargazers_count, ts: Date.now() }));
        } catch (_) {}
      })
      .catch(function () {});
  }

  function applyVersion(tag) {
    if (!tag) return;
    document.querySelectorAll('[data-gh-version]').forEach(function (el) {
      el.textContent = tag;
    });
    document.querySelectorAll('[data-gh-release-link]').forEach(function (el) {
      el.href = 'https://github.com/h3ma209/Blitz/releases/tag/' + tag;
    });
  }

  function loadLatestRelease() {
    var cacheKey = 'blitz_gh_release';
    try {
      var cached = JSON.parse(sessionStorage.getItem(cacheKey) || 'null');
      if (cached && Date.now() - cached.ts < 600000) {
        applyVersion(cached.tag);
        return;
      }
    } catch (_) {}

    fetch('https://api.github.com/repos/h3ma209/Blitz/releases/latest', {
      headers: { Accept: 'application/vnd.github+json' }
    })
      .then(function (r) { return r.ok ? r.json() : null; })
      .then(function (data) {
        if (!data || !data.tag_name) return;
        applyVersion(data.tag_name);
        try {
          sessionStorage.setItem(cacheKey, JSON.stringify({ tag: data.tag_name, ts: Date.now() }));
        } catch (_) {}
      })
      .catch(function () {});
  }

  function init() {
    loadBlitzStars();
    loadLatestRelease();
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
