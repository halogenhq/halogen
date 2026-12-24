// @vitest-environment jsdom
import { settle } from '@ui-sdk/core/testing';
import { fireEvent, screen, waitFor, within } from '@testing-library/vue';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick, ref, shallowRef, type Component } from 'vue';
import { AttachmentTrigger } from '@/components/ui/attachment';
import { BubbleContent } from '@/components/ui/bubble';
import { Button } from '@/components/ui/button';
import { ButtonGroupText } from '@/components/ui/button-group';
import { Calendar } from '@/components/ui/calendar';
import { CodeBlockCopyButton } from '@/components/ui/code-block';
import { InputOTP, InputOTPGroup, InputOTPSlot } from '@/components/ui/input-otp';
import { Item } from '@/components/ui/item';
import { Marker } from '@/components/ui/marker';
import { SidebarProvider, SidebarTrigger, useSidebar } from '@/components/ui/sidebar';
import { Slider } from '@/components/ui/slider';
import { Textarea } from '@/components/ui/textarea';
import { toast } from '@/components/ui/toast';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { render } from '@/test/render';
import { drawVue } from '../../../preview/draw';
import { scenes } from '../../../preview/scenes';

// The preview's scenes hold the parts as the registry's examples do.
const show = (name: string) => render(() => () => scenes[name](drawVue, ({ title }) => void toast(title)));
const button = (name: string) => screen.getByRole('button', { name });

afterEach(() => {
    vi.restoreAllMocks();
    vi.useRealTimers();
});

describe('the popups', () => {
    it.each([
        ['dialog', 'Rename', 'dialog', 'Rename the post'],
        ['alert-dialog', 'Delete post', 'alertdialog', 'Delete the post?'],
        ['sheet', 'Open', 'dialog', 'Comment'],
        ['popover', 'Filter', 'dialog', 'Filter'],
    ])(
        '%s opens from its trigger, takes its title for its name and gives the focus back',
        async (scene, name, role, title) => {
            const user = userEvent.setup();
            show(scene);
            const trigger = button(name);
            await user.click(trigger);
            await settle();
            const popup = screen.getByRole(role, { name: title });
            expect(popup.contains(document.activeElement)).toBe(true);
            await user.keyboard('{Escape}');
            await settle();
            expect(screen.queryByRole(role)).toBeNull();
            expect(document.activeElement).toBe(trigger);
        },
    );

    it("closes a dialog from its corner's button and from its footer's", async () => {
        const user = userEvent.setup();
        show('dialog');
        for (const index of [0, 1]) {
            await user.click(button('Rename'));
            await settle();
            await user.click(within(screen.getByRole('dialog')).getAllByRole('button', { name: 'Close' })[index]);
            await settle();
            expect(screen.queryByRole('dialog')).toBeNull();
        }
    });

    it('moves along a menu by the keys, checks its items and opens its submenu', async () => {
        const user = userEvent.setup();
        show('dropdown-menu');
        button('Actions').focus();
        await user.keyboard('{Enter}');
        await settle();
        expect(document.activeElement).toBe(screen.getByRole('menuitem', { name: /Edit/ }));
        const pinned = screen.getByRole('menuitemcheckbox', { name: 'Pinned' });
        expect(pinned.getAttribute('aria-checked')).toBe('true');
        await user.click(screen.getByRole('menuitemradio', { name: 'Board' }));
        await settle();
        if (!screen.queryByRole('menu')) await user.click(button('Actions'));
        await settle();
        expect(screen.getByRole('menuitemradio', { name: 'Board' }).getAttribute('aria-checked')).toBe('true');

        screen.getByRole('menuitem', { name: 'Move to' }).focus();
        await user.keyboard('{ArrowRight}');
        await settle();
        expect(document.activeElement).toBe(screen.getByRole('menuitem', { name: 'Archive' }));
    });
});

describe('the lists', () => {
    it('picks an option of a select, which its trigger then says', async () => {
        const user = userEvent.setup();
        show('select');
        const trigger = screen.getByRole('combobox', { name: 'Status' });
        expect(trigger.textContent).toBe('Draft');
        await user.click(trigger);
        await settle();
        await user.click(screen.getByRole('option', { name: 'Published' }));
        await settle();
        expect(trigger.textContent).toBe('Published');
    });

    it("filters a combobox's options as the user types, and clears its value", async () => {
        const user = userEvent.setup();
        show('combobox');
        const input = screen.getByRole<HTMLInputElement>('combobox', { name: 'Status' });
        await user.click(input);
        await user.keyboard('pub');
        await settle();
        expect(screen.getAllByRole('option').map((option) => option.textContent)).toEqual(['Published']);
        await user.keyboard('{ArrowDown}{Enter}');
        await settle();
        expect(input.value).toBe('Published');
        // The registry leaves the button's name to its caller.
        await user.click(screen.getAllByRole('button').at(-1)!);
        await settle();
        expect(input.value).toBe('');
    });

    it("filters a command's items, and says when none is left", async () => {
        const user = userEvent.setup();
        show('command');
        const input = screen.getByPlaceholderText('Search');
        await user.type(input, 'com');
        await settle();
        const shown = () => screen.queryAllByRole('option').map((option) => option.textContent);
        expect(shown()).toEqual(['Comments']);
        await user.type(input, 'xyz');
        await settle();
        expect(shown()).toEqual([]);
        expect(screen.getByText('No results')).toBeTruthy();
    });
});

describe('the controls', () => {
    it("binds a slider's value, a list of them or one, and moves by the keys", async () => {
        const range = ref<number | number[]>([20, 70]);
        render(
            () => () => h(Slider, { modelValue: range.value, 'onUpdate:modelValue': (value) => (range.value = value) }),
        );
        const thumbs = screen.getAllByRole('slider');
        expect(thumbs).toHaveLength(2);
        const user = userEvent.setup();
        thumbs[1].focus();
        await user.keyboard('{ArrowRight}');
        expect(range.value).toEqual([20, 71]);
    });

    it("fills a code's slots as the user types, and refuses what isn't a digit", async () => {
        const user = userEvent.setup();
        const done = vi.fn();
        render(
            () => () =>
                h(InputOTP, { maxLength: 3, 'aria-label': 'Code', onValueCommit: done }, () =>
                    h(InputOTPGroup, () => [0, 1, 2].map((index) => h(InputOTPSlot, { index }))),
                ),
        );
        const slots = () =>
            [...document.querySelectorAll('[data-slot="otp-input-slot"]')].map((slot) => slot.textContent?.trim());
        await user.click(screen.getByLabelText('Code'));
        await user.keyboard('1a2');
        expect(slots()).toEqual(['1', '2', '']);
        expect(document.querySelectorAll('[data-active="true"]')).toHaveLength(1);
        await user.keyboard('3');
        expect(slots()).toEqual(['1', '2', '3']);
        expect(done.mock.calls[0]?.[0]).toBe('123');
    });

    it("gives a toggle group's variant and size to its items, and keeps one pressed", async () => {
        const user = userEvent.setup();
        const size = ref<'sm' | 'lg'>('sm');
        render(
            () => () =>
                h(
                    ToggleGroup,
                    { variant: 'outline', size: size.value, defaultValue: ['list'], 'aria-label': 'View' },
                    () => [
                        h(ToggleGroupItem, { value: 'list' }, () => 'List'),
                        h(ToggleGroupItem, { value: 'board' }, () => 'Board'),
                    ],
                ),
        );
        const [list, board] = screen.getAllByText(/List|Board/);
        expect([list.dataset.variant, list.dataset.size]).toEqual(['outline', 'sm']);
        size.value = 'lg';
        await nextTick();
        expect(board.dataset.size).toBe('lg');
        await user.click(board);
        expect([list, board].map((item) => item.hasAttribute('data-pressed'))).toEqual([false, true]);
    });

    it('starts a textarea from its default and binds its text', async () => {
        const user = userEvent.setup();
        const text = ref('Bound');
        render(() => () => [
            h(Textarea, { 'aria-label': 'Own', defaultValue: 'Own' }),
            h(Textarea, {
                'aria-label': 'Bound',
                modelValue: text.value,
                'onUpdate:modelValue': (value?: string) => (text.value = value ?? ''),
            }),
        ]);
        const own = screen.getByLabelText<HTMLTextAreaElement>('Own');
        await user.type(own, '!');
        expect(own.value).toBe('Own!');
        await user.type(screen.getByLabelText('Bound'), '!');
        expect(text.value).toBe('Bound!');
    });

    it("steps through a calendar's months and picks a day", async () => {
        const user = userEvent.setup();
        const day = ref('2026-12-24');
        render(
            () => () =>
                h(Calendar, {
                    value: day.value,
                    defaultMonth: '2026-12',
                    'onUpdate:value': (value: unknown) => (day.value = value as string),
                }),
        );
        expect(screen.getByText('December 2026')).toBeTruthy();
        await user.click(button('Previous month'));
        await settle();
        expect(screen.getByText('November 2026')).toBeTruthy();
        await user.click(screen.getByText('12'));
        expect(day.value).toBe('2026-11-12');
    });

    it('copies a code block and says so for a moment', async () => {
        const writeText = vi.fn(() => Promise.resolve());
        vi.stubGlobal('navigator', Object.create(navigator, { clipboard: { value: { writeText } } }));
        vi.useFakeTimers();
        render(() => () => h(CodeBlockCopyButton, { value: 'fn main() {}' }));
        await fireEvent.click(button('Copy'));
        await vi.advanceTimersByTimeAsync(0);
        expect(writeText).toHaveBeenCalledExactlyOnceWith('fn main() {}');
        expect(button('Copied')).toBeTruthy();
        await vi.advanceTimersByTimeAsync(2000);
        expect(button('Copy')).toBeTruthy();
        vi.unstubAllGlobals();
    });
});

describe('the sidebar', () => {
    const State = {
        setup() {
            const { state, openMobile } = useSidebar();
            return () => h('output', `${state.value} ${openMobile.value}`);
        },
    };
    const page = (props = {}) => render(() => () => h(SidebarProvider, props, () => [h(SidebarTrigger), h(State)]));
    const state = () => screen.getByRole('status').textContent;

    it('collapses from its trigger and its shortcut, and keeps the state in a cookie', async () => {
        page();
        expect(state()).toBe('expanded false');
        await fireEvent.click(button('Toggle Sidebar'));
        expect(state()).toBe('collapsed false');
        expect(document.cookie).toContain('sidebar_state=false');
        await fireEvent.keyDown(window, { key: 'b', ctrlKey: true });
        expect(state()).toBe('expanded false');
    });

    it('opens over the page on a phone, and leaves the docked state alone', async () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        page();
        await nextTick();
        await fireEvent.click(button('Toggle Sidebar'));
        expect(state()).toBe('expanded true');
    });

    it('asks its parent for the state that it controls', async () => {
        const onUpdate = vi.fn();
        page({ open: true, 'onUpdate:open': onUpdate });
        await fireEvent.click(button('Toggle Sidebar'));
        expect(onUpdate).toHaveBeenCalledExactlyOnceWith(false);
        expect(state()).toBe('expanded false');
    });
});

describe('the rest', () => {
    it('shows a toast in the region and closes it', async () => {
        const user = userEvent.setup();
        show('toast');
        await user.click(button('Show'));
        await settle();
        expect(screen.getByText('Published')).toBeTruthy();
        await user.click(button('Close toast'));
        await waitFor(() => expect(screen.queryByText('Published')).toBeNull());
    });

    it('draws a button as the link of its render slot, with its classes and its children', () => {
        render(
            () => () =>
                h(
                    Button,
                    { variant: 'outline' },
                    {
                        default: () => 'Posts',
                        render: ({ props, children }: { props: object; children: object }) =>
                            h('a', { ...props, href: '/posts' }, h(children)),
                    },
                ),
        );
        const link = screen.getByRole('link', { name: 'Posts' });
        expect(link.dataset.slot).toBe('button');
        expect(link.classList).toContain('border-border');
    });

    it('draws the children of a render slot again with the component, their values tracked or not', async () => {
        const draw = shallowRef('Posts');
        const parts = [Button, Item, Marker, BubbleContent, AttachmentTrigger, ButtonGroupText];
        render(() => () => {
            const text = draw.value;
            const slots = {
                default: () => text,
                render: ({ props, children }: { props: object; children: object }) => h('p', props, h(children)),
            };
            return parts.map((part) => h(part as Component, null, slots));
        });
        expect(screen.getAllByText('Posts')).toHaveLength(parts.length);
        draw.value = 'Comments';
        await nextTick();
        expect(screen.getAllByText('Comments')).toHaveLength(parts.length);
    });

    it.each(Object.keys(scenes))('%s mounts without a warning', (name) => {
        const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
        const { container } = show(name);
        expect(container.childElementCount).toBeGreaterThan(0);
        expect(warn.mock.calls.map(([message]) => message)).toEqual([]);
    });
});
