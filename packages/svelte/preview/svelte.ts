import '@halogenhq/core/fonts.css';
import './preview.css';
import { mount } from 'svelte';
import { toast } from '@/components/ui/toast';
import Chart from './chart.svelte';
import { drawSvelte } from './draw';
import { scene } from './frame';
import Node from './node.svelte';
import { scenes, type ToastOptions } from './scenes';
import SideBySide from './side-by-side.svelte';

const target = document.getElementById('app')!;
const show = ({ title, ...options }: ToastOptions) => void toast(title, options);
const drawn = scenes[scene ?? '']?.(drawSvelte, show);

if (drawn) mount(Node, { target, props: { node: drawn } });
else mount(scene === 'chart' ? Chart : SideBySide, { target });
