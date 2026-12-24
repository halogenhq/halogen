import '@halogenhq/core/fonts.css';
import './preview.css';
import { createApp, h } from 'vue';
import { toast } from '@/components/ui/toast';
import Chart from './chart.vue';
import { scene } from './frame';
import SideBySide from './side-by-side.vue';
import { drawVue } from './draw';
import { scenes, type ToastOptions } from './scenes';

const show = ({ title, ...options }: ToastOptions) => void toast(title, options);
const drawn = () => (scene === 'chart' ? h(Chart) : scenes[scene ?? '']?.(drawVue, show));

createApp(scene ? { render: drawn } : SideBySide).mount('#app');
