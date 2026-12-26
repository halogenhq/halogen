// @vitest-environment jsdom
import { runUploads } from '@halogenhq/conformance';
import { mount } from '@/test/mount-scene';

runUploads({ mount });
