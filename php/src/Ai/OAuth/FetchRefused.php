<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use RuntimeException;

/**
 * The URL may not be fetched, or serves something else than what was asked. A later try fails alike.
 *
 * @internal
 */
final class FetchRefused extends RuntimeException {}
