<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Halogen\Http\Appearance;
use Illuminate\Cookie\Middleware\EncryptCookies as Middleware;

/** @internal */
final class EncryptCookies extends Middleware
{
    // The browser writes these itself.
    protected $except = [Appearance::COOKIE, Appearance::SCHEME_COOKIE, 'sidebar_state'];
}
