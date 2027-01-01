<?php

declare(strict_types=1);

namespace Halogen\Redirects;

/**
 * Where the redirects lead an address.
 *
 * @internal
 */
final readonly class Lead
{
    /**
     * @param  string|null  $address  Null when the address has no redirect.
     * @param  bool  $isBroken  Whether it leads back to itself, or to an address that the plugin doesn't allow.
     */
    public function __construct(public ?Redirect $redirect = null, public ?string $address = null, public bool $isBroken = false) {}
}
