import http from 'k6/http';
import { Counter } from 'k6/metrics';

// One login for each user, since the panel answers the page visits of one session one at a time.
const { cookies, version } = JSON.parse(open(__ENV.SESSIONS));
const bad = new Counter('bad');

export const options = {
    vus: Number(__ENV.USERS),
    duration: __ENV.DURATION,
    discardResponseBodies: true,
    hosts: { 'localhost:8001': '127.0.0.1:8001' },
    summaryTrendStats: ['count', 'avg', 'min', 'med', 'p(90)', 'p(95)', 'p(99)', 'max'],
};

export default function () {
    const response = http.get(`http://localhost:8001${__ENV.PATHNAME}`, {
        redirects: 0,
        jar: new http.CookieJar(),
        headers: {
            Cookie: cookies[__VU - 1],
            'X-Inertia': 'true',
            'X-Inertia-Version': version,
            'X-Requested-With': 'XMLHttpRequest',
            Accept: 'text/html, application/xhtml+xml',
            'Accept-Encoding': 'identity',
            'Sec-Fetch-Site': 'same-origin',
        },
    });
    if (response.status !== 200 || !response.headers['X-Inertia']) bad.add(1, { status: String(response.status) });
}

export function handleSummary(data) {
    return { [__ENV.OUT]: JSON.stringify(data.metrics) };
}
