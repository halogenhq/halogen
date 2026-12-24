import { openActionLink, type ActionLink } from '@halogenhq/core/action-link';
import { onMounted } from 'vue';

// Opens the action that the page's address names, once, as the page shows (see `openActionLink`).
export function useActionLink(open: (link: ActionLink) => boolean) {
    onMounted(() => openActionLink(open));
}
