import { http, HttpNetworkError, HttpResponseError } from '@inertiajs/core';
import { errorMessage } from './writes';

// Without an answer of the application, as during its restart: a proxy's, and those of Cloudflare.
const GATEWAY = [502, 504, 520, 521, 522, 523, 524, 525, 526, 530];

// Inertia covers the page with whatever isn't one of its own, such as a proxy's 502. Such an answer fails its request
// like a lost connection instead, which a reload in the background keeps to itself, a visit offers to try again and a
// form says beside its buttons. An answer of the application's own has Inertia's header or a message.
//
// So does the empty 200 that Safari makes up for a request on a connection that the server had closed. The application
// answers no visit with one, though it may answer another request so, and the handlers of a response don't tell which
// request it's for.
/** @internal */
export function followGateway(): () => void {
    const client = http.getClient();
    http.setClient({
        request: async (config) => {
            const response = await client.request(config);
            const { status, data, headers } = response;
            if (config.headers?.['X-Inertia'] && status === 200 && data === '' && !headers['x-inertia']) {
                throw new HttpNetworkError('The server answered nothing', config.url);
            }
            return response;
        },
    });
    const stop = http.onError((error) => {
        if (!(error instanceof HttpResponseError)) return;
        const { status, headers } = error.response;
        if (!GATEWAY.includes(status) || headers['x-inertia'] || errorMessage(error) !== undefined) return;
        throw new HttpNetworkError(`The gateway answered ${status}`, error.url, error);
    });
    return () => {
        stop();
        http.setClient(client);
    };
}
