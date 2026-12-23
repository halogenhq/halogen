<?php

declare(strict_types=1);

namespace Halogen\DevMcp;

use RuntimeException;

/**
 * What is wrong with a call, in words for the agent.
 *
 * @internal
 */
final class Refusal extends RuntimeException {}
