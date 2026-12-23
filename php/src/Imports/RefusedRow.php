<?php

declare(strict_types=1);

namespace Halogen\Imports;

use RuntimeException;

/**
 * A row that the import itself refuses, in the words that its user reads.
 *
 * @internal
 */
final class RefusedRow extends RuntimeException {}
