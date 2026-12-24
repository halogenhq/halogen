export type Props = Record<string, unknown>;
// `as` is what a part draws itself as, React's `render`. A type is an element's name, or a part's or an icon's.
export type Draw<Node> = (
    type: string,
    props?: (Props & { as?: [type: string, props?: Props] }) | null,
    ...children: (Node | string)[]
) => Node;

export type ToastOptions = { title: string; description: string; type: 'success' };
type Toast = (options: ToastOptions) => void;
type Scene = <Node>(h: Draw<Node>, toast: Toast) => Node;

const column = { class: 'flex flex-col items-start gap-4 p-6' };
const row = { class: 'flex flex-wrap items-center gap-3' };

const variants = ['default', 'outline', 'secondary', 'ghost', 'destructive', 'link'];
const sizes = ['xs', 'sm', 'default', 'lg'];
const statuses = ['Draft', 'In review', 'Published'];

// What the forge's scenes say, in each primitive's own parts, with the same content in both renderers.
export const scenes: Record<string, Scene> = {
    alert: (h) =>
        h(
            'div',
            column,
            h(
                'Alert',
                null,
                h('InfoIcon'),
                h('AlertTitle', null, 'Comments are held'),
                h('AlertDescription', null, 'An editor approves each comment.'),
                h('AlertAction', null, h('Button', { size: 'xs', variant: 'outline' }, 'Review')),
            ),
            h(
                'Alert',
                { variant: 'destructive' },
                h('CircleAlertIcon'),
                h('AlertTitle', null, 'Not saved'),
                h('AlertDescription', null, 'Check your connection.'),
            ),
        ),
    'alert-dialog': (h) =>
        h(
            'div',
            column,
            h(
                'AlertDialog',
                null,
                h('AlertDialogTrigger', { as: ['Button', { variant: 'destructive' }] }, 'Delete post'),
                h(
                    'AlertDialogContent',
                    null,
                    h(
                        'AlertDialogHeader',
                        null,
                        h('AlertDialogMedia', null, h('Trash2Icon')),
                        h('AlertDialogTitle', null, 'Delete the post?'),
                        h('AlertDialogDescription', null, 'Its 12 comments go with it.'),
                    ),
                    h(
                        'AlertDialogFooter',
                        null,
                        h('AlertDialogCancel', null, 'Cancel'),
                        h('AlertDialogAction', { variant: 'destructive' }, 'Delete'),
                    ),
                ),
            ),
        ),
    attachment: (h) =>
        h(
            'div',
            column,
            h(
                'AttachmentGroup',
                null,
                h(
                    'Attachment',
                    null,
                    h('AttachmentMedia', null, h('FileTextIcon')),
                    h(
                        'AttachmentContent',
                        null,
                        h('AttachmentTitle', null, 'outline.pdf'),
                        h('AttachmentDescription', null, '240 KB'),
                    ),
                    h('AttachmentActions', null, h('AttachmentAction', { 'aria-label': 'Remove' }, h('XIcon'))),
                ),
            ),
        ),
    avatar: (h) =>
        h(
            'div',
            { class: 'flex items-center gap-4 p-6' },
            ...['sm', 'default', 'lg'].map((size) =>
                h('Avatar', { size, key: size }, h('AvatarFallback', null, 'LN'), h('AvatarBadge')),
            ),
            h(
                'AvatarGroup',
                null,
                h('Avatar', null, h('AvatarFallback', null, 'MA')),
                h('Avatar', null, h('AvatarFallback', null, 'TU')),
                h('AvatarGroupCount', null, '+3'),
            ),
        ),
    badge: (h) =>
        h(
            'div',
            { class: 'flex flex-wrap gap-2 p-6' },
            ...variants.map((variant) => h('Badge', { variant, key: variant }, variant)),
        ),
    breadcrumb: (h) =>
        h(
            'div',
            column,
            h(
                'Breadcrumb',
                null,
                h(
                    'BreadcrumbList',
                    null,
                    h('BreadcrumbItem', null, h('BreadcrumbLink', { href: '#posts' }, 'Posts')),
                    h('BreadcrumbSeparator'),
                    h('BreadcrumbItem', null, h('BreadcrumbEllipsis')),
                    h('BreadcrumbSeparator'),
                    h('BreadcrumbItem', null, h('BreadcrumbPage', null, 'Lifetimes')),
                ),
            ),
        ),
    bubble: (h) =>
        h(
            'div',
            { class: 'flex flex-col gap-6 p-6' },
            h('Bubble', { variant: 'muted' }, h('BubbleContent', null, 'Cut the intro?')),
            h(
                'Bubble',
                { align: 'end' },
                h('BubbleContent', null, 'Yes, it says too much.'),
                h('BubbleReactions', null, 'OK'),
            ),
        ),
    button: (h) =>
        h(
            'div',
            column,
            h('div', row, ...variants.map((variant) => h('Button', { variant, key: variant }, variant))),
            h(
                'div',
                row,
                ...sizes.map((size) =>
                    h('Button', { size, key: size }, h('PlusIcon', { 'data-icon': 'inline-start' }), size),
                ),
            ),
            h(
                'div',
                row,
                h('Button', { size: 'icon', variant: 'outline', 'aria-label': 'Add' }, h('PlusIcon')),
                h('Button', { disabled: true }, 'Disabled'),
                h('Button', { variant: 'outline', as: ['a', { href: '#posts' }] }, 'A link'),
            ),
        ),
    'button-group': (h) =>
        h(
            'div',
            column,
            h(
                'ButtonGroup',
                null,
                h('ButtonGroupText', null, 'Sort'),
                h('Button', { variant: 'outline' }, 'Newest'),
                h('ButtonGroupSeparator'),
                h('Button', { variant: 'outline', size: 'icon', 'aria-label': 'More' }, h('ChevronDownIcon')),
            ),
        ),
    calendar: (h) =>
        h(
            'div',
            column,
            h('Calendar', { defaultValue: '2026-12-24', defaultMonth: '2026-12', class: 'rounded-lg border' }),
            h('Calendar', { defaultMonth: '2026-12', captionLayout: 'dropdown', showOutsideDays: false }),
        ),
    card: (h) =>
        h(
            'div',
            column,
            h(
                'Card',
                { class: 'w-full max-w-sm' },
                h(
                    'CardHeader',
                    null,
                    h('CardTitle', null, 'Posts'),
                    h('CardDescription', null, 'This month'),
                    h('CardAction', null, h('Badge', { variant: 'secondary' }, '+4')),
                ),
                h('CardContent', null, '42 published'),
                h('CardFooter', null, h('Button', { size: 'sm', variant: 'outline' }, 'View all')),
            ),
        ),
    checkbox: (h) =>
        h(
            'div',
            column,
            h('Checkbox', { 'aria-label': 'Off' }),
            h('Checkbox', { 'aria-label': 'On', defaultChecked: true }),
            h('Checkbox', { 'aria-label': 'Some', defaultChecked: 'indeterminate' }),
            h('Checkbox', { 'aria-label': 'Disabled', disabled: true }),
            h('Checkbox', { 'aria-label': 'Invalid', 'aria-invalid': true }),
        ),
    'code-block': (h) =>
        h(
            'div',
            { class: 'p-6' },
            h(
                'CodeBlock',
                null,
                h(
                    'CodeBlockHeader',
                    null,
                    h('CodeBlockTitle', null, 'main.rs'),
                    h('CodeBlockActions', null, h('CodeBlockCopyButton', { value: 'fn main() {}' })),
                ),
                h('CodeBlockContent', null, 'fn main() {}'),
            ),
        ),
    collapsible: (h) =>
        h(
            'div',
            column,
            h(
                'Collapsible',
                null,
                h('CollapsibleTrigger', { as: ['Button', { variant: 'outline' }] }, 'Details'),
                h('CollapsibleContent', null, 'Written in March.'),
            ),
        ),
    combobox: (h) =>
        h(
            'div',
            column,
            h(
                'Combobox',
                null,
                h('ComboboxInput', { placeholder: 'Pick a status', 'aria-label': 'Status', showClear: true }),
                h(
                    'ComboboxContent',
                    null,
                    h('ComboboxEmpty', null, 'No status'),
                    h(
                        'ComboboxList',
                        null,
                        h(
                            'ComboboxGroup',
                            null,
                            h('ComboboxLabel', null, 'Statuses'),
                            ...statuses.map((status) => h('ComboboxItem', { value: status, key: status }, status)),
                        ),
                    ),
                ),
            ),
        ),
    'combobox-chips': (h) =>
        h(
            'div',
            column,
            h(
                'Combobox',
                { multiple: true, defaultValue: ['Draft', 'Published'] },
                h(
                    'ComboboxChips',
                    null,
                    h('ComboboxChip', { value: 'Draft' }, 'Draft'),
                    h('ComboboxChip', { value: 'Published' }, 'Published'),
                    h('ComboboxChipsInput', { 'aria-label': 'Statuses' }),
                ),
                h(
                    'ComboboxContent',
                    null,
                    h(
                        'ComboboxList',
                        null,
                        ...statuses.map((status) => h('ComboboxItem', { value: status, key: status }, status)),
                    ),
                ),
            ),
        ),
    'command-dialog': (h) =>
        h(
            'CommandDialog',
            { defaultOpen: true },
            h(
                'Command',
                { label: 'Go to' },
                h('CommandInput', { placeholder: 'Search' }),
                h('CommandList', null, h('CommandItem', { value: 'posts' }, 'Posts')),
            ),
        ),
    command: (h) =>
        h(
            'div',
            column,
            h(
                'Command',
                { class: 'max-w-sm border', label: 'Go to' },
                h('CommandInput', { placeholder: 'Search' }),
                h(
                    'CommandList',
                    null,
                    h('CommandEmpty', null, 'No results'),
                    h(
                        'CommandGroup',
                        { heading: 'Pages' },
                        h(
                            'CommandItem',
                            { value: 'posts' },
                            h('FileTextIcon'),
                            'Posts',
                            h('CommandShortcut', null, 'G P'),
                        ),
                        h('CommandItem', { value: 'comments' }, 'Comments'),
                    ),
                    h('CommandSeparator'),
                    h('CommandGroup', { heading: 'Actions' }, h('CommandItem', { value: 'new' }, 'New post')),
                ),
            ),
        ),
    dialog: (h) =>
        h(
            'div',
            column,
            h(
                'Dialog',
                null,
                h('DialogTrigger', { as: ['Button', { variant: 'outline' }] }, 'Rename'),
                h(
                    'DialogContent',
                    null,
                    h(
                        'DialogHeader',
                        null,
                        h('DialogTitle', null, 'Rename the post'),
                        h('DialogDescription', null, 'Its address stays.'),
                    ),
                    h('Input', { 'aria-label': 'Title', defaultValue: 'Lifetimes' }),
                    h('DialogFooter', { showCloseButton: true }, h('Button', null, 'Save')),
                ),
            ),
        ),
    'dropdown-menu': (h) =>
        h(
            'div',
            column,
            h(
                'DropdownMenu',
                null,
                h('DropdownMenuTrigger', { as: ['Button', { variant: 'outline' }] }, 'Actions'),
                h(
                    'DropdownMenuContent',
                    null,
                    h(
                        'DropdownMenuGroup',
                        null,
                        h('DropdownMenuLabel', null, 'Post'),
                        h('DropdownMenuItem', null, h('PencilIcon'), 'Edit', h('DropdownMenuShortcut', null, 'E')),
                        h('DropdownMenuItem', { disabled: true }, 'Publish'),
                    ),
                    h('DropdownMenuSeparator'),
                    h('DropdownMenuCheckboxItem', { defaultChecked: true }, 'Pinned'),
                    h(
                        'DropdownMenuRadioGroup',
                        { defaultValue: 'list' },
                        h('DropdownMenuRadioItem', { value: 'list' }, 'List'),
                        h('DropdownMenuRadioItem', { value: 'board' }, 'Board'),
                    ),
                    h(
                        'DropdownMenuSub',
                        null,
                        h('DropdownMenuSubTrigger', null, 'Move to'),
                        h('DropdownMenuSubContent', null, h('DropdownMenuItem', null, 'Archive')),
                    ),
                    h('DropdownMenuItem', { variant: 'destructive' }, 'Delete'),
                ),
            ),
        ),
    empty: (h) =>
        h(
            'div',
            { class: 'p-6' },
            h(
                'Empty',
                { class: 'border' },
                h(
                    'EmptyHeader',
                    null,
                    h('EmptyMedia', { variant: 'icon' }, h('InboxIcon')),
                    h('EmptyTitle', null, 'No posts'),
                    h('EmptyDescription', null, 'Write the first one.'),
                ),
                h('EmptyContent', null, h('Button', { size: 'sm' }, 'New post')),
            ),
        ),
    field: (h) =>
        h(
            'div',
            { class: 'max-w-md p-6' },
            h(
                'FieldSet',
                null,
                h('FieldLegend', null, 'Post'),
                h(
                    'FieldGroup',
                    null,
                    h(
                        'Field',
                        null,
                        h('FieldLabel', { for: 'title', htmlFor: 'title' }, 'Title'),
                        h('Input', { id: 'title' }),
                        h('FieldDescription', null, 'Under 60 characters.'),
                    ),
                    h('FieldSeparator', null, 'or'),
                    h(
                        'Field',
                        { 'data-invalid': true },
                        h('FieldLabel', { for: 'slug', htmlFor: 'slug' }, 'Slug'),
                        h('Input', { id: 'slug', 'aria-invalid': true }),
                        h('FieldError', { errors: [{ message: 'It is taken.' }] }),
                    ),
                    h(
                        'Field',
                        { orientation: 'horizontal' },
                        h('Switch', { 'aria-label': 'Pinned' }),
                        h('FieldContent', null, h('FieldTitle', null, 'Pinned')),
                    ),
                ),
            ),
        ),
    'hover-card': (h) =>
        h(
            'div',
            column,
            h(
                'HoverCard',
                null,
                h('HoverCardTrigger', { href: '#linh' }, 'Linh'),
                h('HoverCardContent', null, 'Writes about compilers.'),
            ),
        ),
    input: (h) =>
        h(
            'div',
            column,
            h('Input', { 'aria-label': 'Title', placeholder: 'Title' }),
            h('Input', { 'aria-label': 'Disabled', disabled: true, defaultValue: 'Disabled' }),
            h('Input', { 'aria-label': 'Invalid', 'aria-invalid': true, defaultValue: 'Invalid' }),
            h('Input', { 'aria-label': 'File', type: 'file' }),
        ),
    'input-group': (h) =>
        h(
            'div',
            column,
            h(
                'InputGroup',
                null,
                h('InputGroupAddon', null, h('InputGroupText', null, 'https://')),
                h('InputGroupInput', { 'aria-label': 'Address', placeholder: 'forge.test' }),
                h(
                    'InputGroupAddon',
                    { align: 'inline-end' },
                    h('InputGroupButton', { 'aria-label': 'Copy', size: 'icon-xs' }, h('CopyIcon')),
                ),
            ),
            h(
                'InputGroup',
                null,
                h('InputGroupTextarea', { 'aria-label': 'Reply', placeholder: 'Reply' }),
                h(
                    'InputGroupAddon',
                    { align: 'block-end' },
                    h('InputGroupButton', { variant: 'default', size: 'sm' }, 'Send'),
                ),
            ),
        ),
    'input-otp': (h) =>
        h(
            'div',
            column,
            h(
                'InputOTP',
                { 'aria-label': 'Code', maxLength: 6, defaultValue: '12' },
                h('InputOTPGroup', null, ...[0, 1, 2].map((index) => h('InputOTPSlot', { index, key: index }))),
                h('InputOTPSeparator'),
                h('InputOTPGroup', null, ...[3, 4, 5].map((index) => h('InputOTPSlot', { index, key: index }))),
            ),
        ),
    item: (h) =>
        h(
            'div',
            { class: 'p-6' },
            h(
                'ItemGroup',
                null,
                ...['default', 'outline', 'muted'].map((variant) =>
                    h(
                        'Item',
                        { variant, key: variant },
                        h('ItemMedia', { variant: 'icon' }, h('FileTextIcon')),
                        h(
                            'ItemContent',
                            null,
                            h('ItemTitle', null, 'Lifetimes'),
                            h('ItemDescription', null, 'How a borrow ends.'),
                        ),
                        h('ItemActions', null, h('Button', { size: 'sm', variant: 'outline' }, 'Open')),
                    ),
                ),
                h('ItemSeparator'),
                h('Item', { size: 'sm' }, h('ItemHeader', null, 'Header'), h('ItemFooter', null, 'Footer')),
            ),
        ),
    kbd: (h) =>
        h('div', column, h('Kbd', null, 'Esc'), h('KbdGroup', null, h('Kbd', null, 'Ctrl'), h('Kbd', null, 'B'))),
    label: (h) => h('div', column, h('Label', null, 'Title')),
    marker: (h) =>
        h(
            'div',
            { class: 'flex flex-col gap-4 p-6' },
            ...['default', 'separator', 'border'].map((variant) =>
                h(
                    'Marker',
                    { variant, key: variant },
                    h('MarkerIcon', null, h('CheckIcon')),
                    h('MarkerContent', null, 'Approved by Linh'),
                ),
            ),
        ),
    message: (h) =>
        h(
            'div',
            { class: 'p-6' },
            h(
                'MessageGroup',
                null,
                ...['start', 'end'].map((align) =>
                    h(
                        'Message',
                        { align, key: align },
                        h('MessageAvatar', null, h('Avatar', null, h('AvatarFallback', null, 'LN'))),
                        h(
                            'MessageContent',
                            null,
                            h('MessageHeader', null, 'Linh'),
                            h('Bubble', { variant: 'muted' }, h('BubbleContent', null, 'Ready to publish.')),
                            h('MessageFooter', null, 'Read'),
                        ),
                    ),
                ),
            ),
        ),
    'message-scroller': (h) =>
        h(
            'div',
            { class: 'h-80 p-6' },
            h(
                'MessageScrollerProvider',
                null,
                h(
                    'MessageScroller',
                    null,
                    h(
                        'MessageScrollerViewport',
                        null,
                        h(
                            'MessageScrollerContent',
                            null,
                            ...Array.from({ length: 12 }, (_, index) =>
                                h(
                                    'MessageScrollerItem',
                                    { messageId: `${index}`, key: index },
                                    h('Bubble', { variant: 'muted' }, h('BubbleContent', null, `Message ${index + 1}`)),
                                ),
                            ),
                        ),
                    ),
                    h('MessageScrollerButton'),
                ),
            ),
        ),
    'navigation-menu': (h) =>
        h(
            'div',
            column,
            h(
                'NavigationMenu',
                { 'aria-label': 'Main' },
                h(
                    'NavigationMenuList',
                    null,
                    h(
                        'NavigationMenuItem',
                        { value: 'content' },
                        h('NavigationMenuTrigger', null, 'Content'),
                        h('NavigationMenuContent', null, h('NavigationMenuLink', { href: '#posts' }, 'Posts')),
                    ),
                    h('NavigationMenuItem', { value: 'home' }, h('NavigationMenuLink', { href: '#home' }, 'Home')),
                ),
            ),
        ),
    pagination: (h) =>
        h(
            'div',
            column,
            h(
                'Pagination',
                null,
                h(
                    'PaginationContent',
                    null,
                    h('PaginationItem', null, h('PaginationPrevious', { href: '#1' })),
                    h('PaginationItem', null, h('PaginationLink', { href: '#1' }, '1')),
                    h('PaginationItem', null, h('PaginationLink', { href: '#2', isActive: true }, '2')),
                    h('PaginationItem', null, h('PaginationEllipsis')),
                    h('PaginationItem', null, h('PaginationNext', { href: '#3' })),
                ),
            ),
        ),
    popover: (h) =>
        h(
            'div',
            column,
            h(
                'Popover',
                null,
                h('PopoverTrigger', { as: ['Button', { variant: 'outline' }] }, 'Filter'),
                h(
                    'PopoverContent',
                    { align: 'start' },
                    h(
                        'PopoverHeader',
                        null,
                        h('PopoverTitle', null, 'Filter'),
                        h('PopoverDescription', null, 'Posts that match all.'),
                    ),
                    h('Input', { 'aria-label': 'Title' }),
                ),
            ),
        ),
    progress: (h) =>
        h(
            'div',
            { class: 'max-w-sm p-6' },
            h('Progress', { value: 40 }, h('ProgressLabel', null, 'Importing'), h('ProgressValue')),
        ),
    'radio-group': (h) =>
        h(
            'div',
            column,
            h(
                'RadioGroup',
                { defaultValue: 'draft', 'aria-label': 'Status' },
                h('RadioGroupItem', { value: 'draft', 'aria-label': 'Draft' }),
                h('RadioGroupItem', { value: 'published', 'aria-label': 'Published' }),
                h('RadioGroupItem', { value: 'archived', disabled: true, 'aria-label': 'Archived' }),
            ),
        ),
    'scroll-area': (h) =>
        h(
            'div',
            column,
            h(
                'ScrollArea',
                { class: 'h-32 w-48 rounded-lg border', 'aria-label': 'Log' },
                h(
                    'div',
                    { class: 'p-3' },
                    ...Array.from({ length: 20 }, (_, index) => h('p', { key: index }, `Line ${index + 1}`)),
                ),
            ),
        ),
    select: (h) =>
        h(
            'div',
            column,
            h(
                'Select',
                { placeholder: 'Pick a status', defaultValue: 'Draft' },
                h('SelectTrigger', { 'aria-label': 'Status' }, h('SelectValue')),
                h(
                    'SelectContent',
                    null,
                    h(
                        'SelectGroup',
                        null,
                        h('SelectLabel', null, 'Statuses'),
                        ...statuses.map((status) => h('SelectItem', { value: status, key: status }, status)),
                    ),
                    h('SelectSeparator'),
                    h('SelectItem', { value: 'Archived', disabled: true }, 'Archived'),
                ),
            ),
        ),
    separator: (h) =>
        h(
            'div',
            { class: 'flex h-24 flex-col gap-4 p-6' },
            h('Separator'),
            h('div', { class: 'flex h-5 gap-4' }, 'A', h('Separator', { orientation: 'vertical' }), 'B'),
        ),
    sheet: (h) =>
        h(
            'div',
            column,
            h(
                'Sheet',
                null,
                h('SheetTrigger', { as: ['Button', { variant: 'outline' }] }, 'Open'),
                h(
                    'SheetContent',
                    null,
                    h(
                        'SheetHeader',
                        null,
                        h('SheetTitle', null, 'Comment'),
                        h('SheetDescription', null, 'On Lifetimes'),
                    ),
                    h('SheetFooter', null, h('SheetClose', { as: ['Button', { variant: 'outline' }] }, 'Done')),
                ),
            ),
        ),
    sidebar: (h) =>
        h(
            'SidebarProvider',
            null,
            h(
                'Sidebar',
                { collapsible: 'icon' },
                h('SidebarHeader', null, h('SidebarInput', { placeholder: 'Search', 'aria-label': 'Search' })),
                h(
                    'SidebarContent',
                    null,
                    h(
                        'SidebarGroup',
                        null,
                        h('SidebarGroupLabel', null, 'Newsroom'),
                        h('SidebarGroupAction', { 'aria-label': 'Add' }, h('PlusIcon')),
                        h(
                            'SidebarGroupContent',
                            null,
                            h(
                                'SidebarMenu',
                                null,
                                h(
                                    'SidebarMenuItem',
                                    null,
                                    h(
                                        'SidebarMenuButton',
                                        { isActive: true, tooltip: 'Posts', as: ['a', { href: '#posts' }] },
                                        h('FileTextIcon'),
                                        h('span', null, 'Posts'),
                                    ),
                                    h('SidebarMenuBadge', null, '12'),
                                    h(
                                        'SidebarMenuSub',
                                        null,
                                        h(
                                            'SidebarMenuSubItem',
                                            null,
                                            h('SidebarMenuSubButton', { href: '#drafts' }, h('span', null, 'Drafts')),
                                        ),
                                    ),
                                ),
                                h(
                                    'SidebarMenuItem',
                                    null,
                                    h(
                                        'SidebarMenuButton',
                                        { tooltip: 'Inbox' },
                                        h('InboxIcon'),
                                        h('span', null, 'Inbox'),
                                    ),
                                    h('SidebarMenuAction', { 'aria-label': 'More' }, h('EllipsisIcon')),
                                ),
                            ),
                        ),
                    ),
                    h('SidebarSeparator'),
                ),
                h('SidebarFooter', null, 'Linh'),
                h('SidebarRail'),
            ),
            h(
                'SidebarInset',
                null,
                h('header', { class: 'p-3' }, h('SidebarTrigger')),
                h('p', { class: 'p-3' }, 'The page'),
            ),
        ),
    skeleton: (h) => h('div', column, h('Skeleton', { class: 'h-6 w-48' })),
    slider: (h) =>
        h(
            'div',
            { class: 'flex max-w-sm flex-col gap-8 p-6' },
            h('Slider', { defaultValue: [40], 'aria-label': 'Volume' }),
            h('Slider', { defaultValue: [20, 70], 'aria-label': 'Range' }),
            h('Slider', { defaultValue: [40], disabled: true, 'aria-label': 'Disabled' }),
        ),
    spinner: (h) => h('div', column, h('Spinner'), h('Spinner', { class: 'size-8' })),
    switch: (h) =>
        h(
            'div',
            column,
            h('Switch', { 'aria-label': 'Off' }),
            h('Switch', { 'aria-label': 'On', defaultChecked: true }),
            h('Switch', { 'aria-label': 'Small', size: 'sm', defaultChecked: true }),
            h('Switch', { 'aria-label': 'Disabled', disabled: true }),
        ),
    table: (h) =>
        h(
            'div',
            { class: 'p-6' },
            h(
                'Table',
                null,
                h('TableCaption', null, 'This month'),
                h(
                    'TableHeader',
                    null,
                    h('TableRow', null, h('TableHead', null, 'Post'), h('TableHead', null, 'Reads')),
                ),
                h(
                    'TableBody',
                    null,
                    h('TableRow', null, h('TableCell', null, 'Lifetimes'), h('TableCell', null, '1,204')),
                    h(
                        'TableRow',
                        { 'data-state': 'selected' },
                        h('TableCell', null, 'Traits'),
                        h('TableCell', null, '880'),
                    ),
                ),
                h(
                    'TableFooter',
                    null,
                    h('TableRow', null, h('TableCell', null, 'Total'), h('TableCell', null, '2,084')),
                ),
            ),
        ),
    tabs: (h) =>
        h(
            'div',
            { class: 'flex flex-col gap-6 p-6' },
            ...['default', 'line'].map((variant) =>
                h(
                    'Tabs',
                    { defaultValue: 'post', key: variant },
                    h(
                        'TabsList',
                        { variant },
                        h('TabsTrigger', { value: 'post' }, 'Post'),
                        h('TabsTrigger', { value: 'seo' }, h('SearchIcon'), 'SEO'),
                        h('TabsTrigger', { value: 'log', disabled: true }, 'Log'),
                    ),
                    h('TabsContent', { value: 'post' }, 'The post'),
                    h('TabsContent', { value: 'seo' }, 'The description'),
                ),
            ),
        ),
    textarea: (h) =>
        h(
            'div',
            column,
            h('Textarea', { 'aria-label': 'Body', placeholder: 'Body' }),
            h('Textarea', { 'aria-label': 'Invalid', 'aria-invalid': true, defaultValue: 'Invalid' }),
        ),
    toast: (h, toast) =>
        h(
            'div',
            column,
            h(
                'Button',
                {
                    variant: 'outline',
                    onClick: () => toast({ type: 'success', title: 'Published', description: 'Lifetimes is live.' }),
                },
                'Show',
            ),
            h('Toaster'),
        ),
    toggle: (h) =>
        h(
            'div',
            column,
            h('Toggle', { 'aria-label': 'Bold' }, h('BoldIcon')),
            h('Toggle', { variant: 'outline', defaultPressed: true }, h('ItalicIcon'), 'Italic'),
            h('Toggle', { size: 'sm', disabled: true }, 'Small'),
        ),
    'toggle-group': (h) =>
        h(
            'div',
            column,
            ...[0, 2].map((spacing) =>
                h(
                    'ToggleGroup',
                    { variant: 'outline', spacing, defaultValue: ['list'], 'aria-label': 'View', key: spacing },
                    h('ToggleGroupItem', { value: 'list' }, 'List'),
                    h('ToggleGroupItem', { value: 'board' }, 'Board'),
                ),
            ),
        ),
    tooltip: (h) =>
        h(
            'div',
            { class: 'p-20' },
            h(
                'Tooltip',
                null,
                h('TooltipTrigger', { as: ['Button', { variant: 'outline' }] }, 'Save'),
                h('TooltipContent', null, 'Save the post'),
            ),
        ),
    trace: (h) =>
        h(
            'div',
            { class: 'p-6' },
            h(
                'Trace',
                null,
                h(
                    'TraceLine',
                    null,
                    h('TraceIcon', null, h('SearchIcon')),
                    h('TraceTitle', null, 'Searched the posts'),
                    h('TraceDescription', null, '12 found'),
                ),
                h(
                    'TraceCollapsible',
                    null,
                    h('TraceCollapsibleTrigger', null, h('TraceTitle', null, 'Read three posts')),
                    h('TraceCollapsibleContent', null, 'Lifetimes, Traits, Macros'),
                ),
            ),
        ),
};
