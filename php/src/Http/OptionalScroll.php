<?php

declare(strict_types=1);

namespace Halogen\Http;

use Inertia\IgnoreFirstLoad;
use Inertia\ScrollProp;

/**
 * Pages of a list that the browser asks for as the user opens it.
 *
 * @internal
 *
 * @template T
 *
 * @extends ScrollProp<T>
 */
final class OptionalScroll extends ScrollProp implements IgnoreFirstLoad {}
