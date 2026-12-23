<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use RuntimeException;

/**
 * The URL couldn't be reached, or its server failed, which a later try may get past.
 *
 * @internal
 */
final class FetchUnavailable extends RuntimeException {}
