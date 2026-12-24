<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use RuntimeException;

/**
 * The answer's row runs no more: the user stopped it, or another request found it silent and wrote its end.
 *
 * @internal
 */
final class RunHalted extends RuntimeException {}
