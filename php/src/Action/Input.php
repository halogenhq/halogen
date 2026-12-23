<?php

declare(strict_types=1);

namespace Halogen\Action;

/**
 * What an action's modal collects, or what a page holds: a class whose constructor takes a value for each field, by the
 * field's name. One whose constructor needs nothing may hold them as public properties, such as a package's settings.
 */
interface Input {}
