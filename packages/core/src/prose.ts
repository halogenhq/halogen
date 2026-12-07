/**
 * The styles of rich content, such as a rich editor's or a Markdown preview's: headings, paragraphs, lead paragraphs,
 * lists, quotes, code, links, highlights, small print, images, rules, tables, collapsible sections and grids of columns,
 * which sit side by side from `sm` up, in the theme's colors.
 */
export const proseClass = [
    'text-sm leading-relaxed break-words',
    '[&_:is(p,ul,ol,blockquote,pre,hr)]:my-2 [&>:first-child]:mt-0 [&>:last-child]:mb-0',
    '[&_h1]:mt-4 [&_h1]:mb-2 [&_h1]:text-2xl [&_h1]:font-semibold',
    '[&_h2]:mt-4 [&_h2]:mb-2 [&_h2]:text-xl [&_h2]:font-semibold',
    '[&_h3]:mt-3 [&_h3]:mb-2 [&_h3]:text-lg [&_h3]:font-semibold',
    '[&_:is(h4,h5,h6)]:mt-3 [&_:is(h4,h5,h6)]:mb-2 [&_:is(h4,h5,h6)]:font-semibold',
    '[&_ul]:list-disc [&_ol]:list-decimal [&_:is(ul,ol)]:ps-6 [&_li>p]:my-0',
    '[&_blockquote]:border-s-2 [&_blockquote]:ps-3 [&_blockquote]:text-muted-foreground',
    '[&_code]:rounded [&_code]:bg-muted [&_code]:px-1 [&_code]:py-0.5 [&_code]:font-mono [&_code]:text-[0.85em]',
    '[&_pre]:overflow-x-auto [&_pre]:rounded-md [&_pre]:bg-muted [&_pre]:p-3 [&_pre_code]:bg-transparent [&_pre_code]:p-0',
    '[&_a]:text-primary-text [&_a]:underline [&_a]:underline-offset-2',
    '[&_img]:my-2 [&_img]:max-w-full [&_img]:rounded-md [&_hr]:border-border',
    '[&_.lead]:text-[1.15em] [&_.lead]:text-muted-foreground [&_small]:text-[0.85em]',
    '[&_mark]:rounded-sm [&_mark]:bg-warning-subtle [&_mark]:px-0.5 [&_mark]:text-inherit',
    '[&_details]:my-2 [&_details]:rounded-md [&_details]:border [&_details]:px-3 [&_details]:py-2 [&_summary]:cursor-pointer [&_summary]:font-medium',
    '[&_[data-type=grid]]:my-2 [&_[data-type=grid]]:grid [&_[data-type=grid]]:gap-4 sm:[&_[data-type=grid]]:auto-cols-fr sm:[&_[data-type=grid]]:grid-flow-col',
    '[&_table]:my-2 [&_table]:block [&_table]:overflow-x-auto [&_:is(th,td)]:border [&_:is(th,td)]:px-2 [&_:is(th,td)]:py-1 [&_th]:bg-muted [&_th]:text-start [&_th]:font-medium',
].join(' ');
