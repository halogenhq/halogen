<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use RuntimeException;

/**
 * Ends an answer with a reason in the user's words.
 *
 * @internal
 */
final class RunFailed extends RuntimeException {}
