<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\Accounts\MultiFactorAuthenticationProvider;

/**
 * A factor whose set-up the renderer draws itself.
 *
 * @internal
 */
interface BuiltinFactor extends MultiFactorAuthenticationProvider {}
