<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Action\PageAction;
use Halogen\Action\ResourceAction;
use InvalidArgumentException;

/** A panel's HTTP API: how often a user's programs may call it, and the actions that belong to no resource. */
final class Api
{
    /** @internal */
    public private(set) int $rateLimit = 120;

    /** @internal */
    public private(set) int $writeRateLimit = 30;

    /** @internal */
    public private(set) bool $searches = false;

    /**
     * @internal
     *
     * @var list<class-string<ResourceAction<*, *>>>
     */
    public private(set) array $actions = [];

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** Opens the panel's global search at `search`, sixty times a minute for each user. */
    public function search(): self
    {
        $this->searches = true;

        return $this;
    }

    /** How many calls a user's tokens send in a minute, all of them together. */
    public function rateLimit(int $perMinute): self
    {
        $this->rateLimit = self::positive($perMinute);

        return $this;
    }

    /** How many of those calls write or run an action. */
    public function writeRateLimit(int $perMinute): self
    {
        $this->writeRateLimit = self::positive($perMinute);

        return $this;
    }

    /**
     * Opens an action that one of the panel's pages or the user menu has. A token runs it with the actions of every resource.
     *
     * @param  class-string<PageAction<*>>  $action
     */
    public function action(string $action): self
    {
        $this->actions[] = $action;

        return $this;
    }

    private static function positive(int $perMinute): int
    {
        return $perMinute > 0 ? $perMinute : throw new InvalidArgumentException('A limit of calls a minute is at least 1.');
    }
}
