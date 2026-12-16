import http from 'node:http';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const __dirname = dirname(fileURLToPath(import.meta.url));
const PORT = Number(process.env.PORT || 3000);

// Cargamos el manifest real del ejemplo (fuente canónica NCP).
const manifestPath = join(__dirname, 'public', '.well-known', 'ncp', 'manifest.json');
const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));

function json(res, status, body) {
  res.writeHead(status, {
    'content-type': 'application/json; charset=utf-8',
    'access-control-allow-origin': '*',
  });
  res.end(JSON.stringify(body, null, 2));
}

function readBody(req) {
  return new Promise((resolve) => {
    let data = '';
    req.on('data', (chunk) => { data += chunk; });
    req.on('end', () => {
      if (!data) return resolve({});
      try { resolve(JSON.parse(data)); } catch { resolve({ raw: data }); }
    });
  });
}

const products = manifest.offerings.filter((o) => o.type === 'product');
const services = manifest.offerings.filter((o) => o.type === 'service');

const server = http.createServer(async (req, res) => {
  const url = new URL(req.url || '/', `http://localhost:${PORT}`);

  // Descubrimiento NCP: manifest público (ruta estándar RFC-0003)
  if (req.method === 'GET' && (url.pathname === '/.well-known/ncp/manifest.json' || url.pathname === '/manifest')) {
    return json(res, 200, manifest);
  }

  // PAYABLE: catálogo de productos de belleza
  if (req.method === 'GET' && url.pathname === '/catalog') {
    return json(res, 200, { profile: 'PAYABLE', items: products });
  }

  // BOOKABLE: servicios de SPA reservables
  if (req.method === 'GET' && url.pathname === '/services') {
    return json(res, 200, { profile: 'BOOKABLE', items: services });
  }

  // BOOKABLE: crear retención (hold) de cita - demo didáctica (no persistente)
  if (req.method === 'POST' && url.pathname === '/booking/hold') {
    const body = await readBody(req);
    const offering = services.find((s) => s.id === body.offering_id) || services[0];
    const hold = {
      hold_id: `hold_${Date.now()}`,
      status: 'held',
      offering_id: offering.id,
      offering_name: offering.name,
      requested_slot: body.requested_slot || '2026-12-20T15:00:00-05:00',
      expires_at: new Date(Date.now() + 15 * 60 * 1000).toISOString(),
      price: offering.price,
      note: 'Demo didáctica: la retención no se persiste. En producción el backend de la entidad controla expiración y confirmación.',
    };
    return json(res, 201, hold);
  }

  // Índice simple para humanos
  if (req.method === 'GET' && url.pathname === '/') {
    return json(res, 200, {
      name: manifest.identity.name,
      profiles: manifest.profiles,
      endpoints: {
        manifest: 'GET /.well-known/ncp/manifest.json',
        manifest_alias: 'GET /manifest',
        catalog: 'GET /catalog',
        services: 'GET /services',
        booking_hold: 'POST /booking/hold',
      },
      tip: 'Este backend es una demo didáctica de NCP (no productiva).',
    });
  }

  return json(res, 404, { error: 'Not found', path: url.pathname });
});

server.listen(PORT, () => {
  console.log(`Belleza & Spa Luna demo (NCP) en http://localhost:${PORT}`);
  console.log('GET  /.well-known/ncp/manifest.json  (estándar)');
  console.log('GET  /manifest                        (alias)');
  console.log('GET  /catalog');
  console.log('GET  /services');
  console.log('POST /booking/hold');
});
