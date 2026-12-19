import { createRealtime } from '@halogenhq/core/realtime';
import { toast } from '@/lib/toast';

// The panel's one connection, which its layout opens once its first page has painted.
export const realtime = createRealtime({ notify: (notification) => void toast(notification) });
