<?php

declare(strict_types=1);

namespace Halogen\Action;

use RuntimeException;

/** Fails a bulk action's run on a record, which rolls back its writes. The toast gives the reason. */
final class Fail extends RuntimeException {}
