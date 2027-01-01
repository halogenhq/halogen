import { http, HttpNetworkError, HttpResponseError } from '@inertiajs/core';
import { errorMessage } from './writes';

// Without an answer of the application, as during its restart: a proxy's, and those of Cloudflare.
const GATEWAY = [502, 504, 520, 521, 522, 523, 524, 525, 526, 530];

// Inertia covers the page with whatever isn't one of its own, such as a proxy's 502. Such an answer fails its request
// like a lost connection instead, which a reload in the background keeps to itself, a visit offers to try again and a
// form says beside its buttons. An answer of the application's own has Inertia's header or a message.
/** @internal */
export function followGateway(): () => void {
    return http.onError((error) => {
        if (!(error instanceof HttpResponseError)) return;
        const { status, headers } = error.response;
        if (!GATEWAY.includes(status) || headers['x-inertia'] || errorMessage(error) !== undefined) return;
        throw new HttpNetworkError(`The gateway answered ${status}`, error.url, error);
    });
}
