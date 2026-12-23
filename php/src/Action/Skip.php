<?php

declare(strict_types=1);

namespace Halogen\Action;

use RuntimeException;

/** Leaves a record out of a bulk action's run, which rolls back its writes. The toast gives the reason. */
final class Skip extends RuntimeException {}
