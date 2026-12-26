<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Contracts\Validation\ImplicitRule;

/**
 * One that a blank value has to pass too.
 *
 * @internal
 */
final class ImplicitClosureRule extends ClosureRule implements ImplicitRule {}
