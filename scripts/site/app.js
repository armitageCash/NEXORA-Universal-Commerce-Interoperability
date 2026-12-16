// Búsqueda local sobre assets/search-index.json y anclas en los encabezados. Sin dependencias.
(function () {
  document.querySelectorAll('main h2[id], main h3[id], main h4[id]').forEach(function (h) {
    var a = document.createElement('a');
    a.className = 'anchor'; a.href = '#' + h.id; a.textContent = '#'; a.setAttribute('aria-label', 'Enlace a esta sección');
    h.appendChild(a);
  });
  var q = document.getElementById('q'), out = document.getElementById('results');
  if (!q || !out) return;
  var index = null;
  function load(cb) {
    if (index) return cb();
    fetch('assets/search-index.json').then(function (r) { return r.json(); })
      .then(function (j) { index = j; cb(); }).catch(function () { out.textContent = 'Búsqueda no disponible'; });
  }
  function norm(s) { return s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, ''); }
  q.addEventListener('input', function () {
    var v = norm(q.value.trim());
    out.innerHTML = '';
    if (v.length < 2) return;
    load(function () {
      var words = v.split(/\s+/);
      var hits = [];
      index.forEach(function (e) {
        var t = norm(e.t), x = norm(e.x), score = 0;
        for (var i = 0; i < words.length; i++) {
          if (t.indexOf(words[i]) >= 0) score += 3;
          else if (x.indexOf(words[i]) >= 0) score += 1;
          else return;
        }
        hits.push({ e: e, s: score });
      });
      hits.sort(function (a, b) { return b.s - a.s; });
      hits.slice(0, 8).forEach(function (h) {
        var li = document.createElement('li'), a = document.createElement('a'), s = document.createElement('small');
        a.href = h.e.u; a.textContent = h.e.t; s.textContent = h.e.d;
        li.appendChild(a); li.appendChild(s); out.appendChild(li);
      });
      if (!hits.length) out.innerHTML = '<li><small>Sin resultados</small></li>';
    });
  });
})();
