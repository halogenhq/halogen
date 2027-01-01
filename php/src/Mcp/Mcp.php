<?php

declare(strict_types=1);

namespace Halogen\Mcp;

use Halogen\Action\PageAction;
use Halogen\Action\ResourceAction;
use InvalidArgumentException;

/** A panel's MCP server: how often a user's AI clients may call it, and the actions that belong to no resource. */
final class Mcp
{
    /** @internal */
    public private(set) int $rateLimit = 120;

    /** @internal */
    public private(set) int $writeRateLimit = 30;

    /**
     * @internal
     *
     * @var list<string>
     */
    public private(set) array $allowedOrigins = [];

    /**
     * @internal
     *
     * @var list<class-string<ResourceAction<*, *>>>
     */
    public private(set) array $actions = [];

    /** @internal */
    public private(set) bool $showsScreens = true;

    /** @internal */
    public private(set) ?string $instructions = null;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** What a client's model reads about the application as it connects, after Halogen's own sentences. It widens nothing that a call may do. */
    public function instructions(string $instructions): self
    {
        $this->instructions = $instructions;

        return $this;
    }

    /** How many tools a user's clients call in a minute, all of them together. */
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

    /** Leaves out the tool that shows a table, figures or a record as a card in the chat of a client that draws one. */
    public function withoutScreens(): self
    {
        $this->showsScreens = false;

        return $this;
    }

    /** Lets the pages of these origins call the server, such as `https://claude.ai`. The panel's own may. */
    public function allowedOrigins(string $origin, string ...$others): self
    {
        foreach ([$origin, ...array_values($others)] as $one) {
            if (preg_match('~^https?://[^/?#@\s]+$~Di', $one) !== 1) {
                throw new InvalidArgumentException("[{$one}] is no origin, such as `https://claude.ai`.");
            }
            $this->allowedOrigins[] = self::originOf($one);
        }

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

    /**
     * Without the port that its scheme has anyway.
     *
     * @internal
     */
    public static function originOf(string $origin): string
    {
        $origin = strtolower($origin);
        $port = str_starts_with($origin, 'https:') ? ':443' : ':80';

        return str_ends_with($origin, $port) ? substr($origin, 0, -strlen($port)) : $origin;
    }

    private static function positive(int $perMinute): int
    {
        return $perMinute > 0 ? $perMinute : throw new InvalidArgumentException('A limit of calls a minute is at least 1.');
    }
}
