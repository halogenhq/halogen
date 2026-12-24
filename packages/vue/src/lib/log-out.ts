import { router } from '@inertiajs/vue3';

// Forgets what the browser prefetched for the user.
export function logOut(panelPath: string) {
    router.post(`${panelPath}/logout`, {}, { onSuccess: () => router.flushAll() });
}
