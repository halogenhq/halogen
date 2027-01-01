<?php

declare(strict_types=1);

namespace Halogen\Redirects;

/**
 * A model whose records have a page on the website. Name it to the plugin with `Redirects::owner()`, which then keeps the
 * old address of each renamed record:
 *
 *     final class Post extends Model implements HasLink
 *     {
 *         public function linkColumn(): string { return 'slug'; }
 *
 *         public function link(string $value): string { return "/blog/{$value}"; }
 *     }
 */
interface HasLink
{
    /** The column that the address follows, such as `slug`. */
    public function linkColumn(): string;

    /**
     * The path of the record's page while the column holds `$value`, such as `/blog/rust-in-2026`. A whole URL counts from its
     * path on. Null for a record without a page, such as a draft, which keeps no old address.
     */
    public function link(string $value): ?string;
}
