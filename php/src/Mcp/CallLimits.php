<?php

declare(strict_types=1);

namespace Halogen\Mcp;

use Halogen\Ai\Program;
use Halogen\Ai\Tools\Tool;
use Halogen\Ai\Tools\ToolError;
use Halogen\PanelDefinition;
use Illuminate\Support\Facades\RateLimiter;

/**
 * How many tools a user's clients call in a minute, together, so that no user gets more calls by making more tokens.
 *
 * @internal
 */
final readonly class CallLimits
{
    private const int SECONDS = 60;

    public function __construct(private PanelDefinition $panel) {}

    /** @throws ToolError */
    public function count(Program $program, Tool $tool): void
    {
        $mcp = $this->panel->programs->mcp ?? Mcp::make();
        $user = "{$this->panel->id}:".serialize($program->user->getAuthIdentifier());
        $limits = ["halogen.mcp.calls:{$user}" => $mcp->rateLimit, ...($tool->writes() ? ["halogen.mcp.writes:{$user}" => $mcp->writeRateLimit] : [])];
        foreach ($limits as $key => $most) {
            if (RateLimiter::tooManyAttempts($key, $most)) {
                throw ToolError::tooManyCalls(RateLimiter::availableIn($key));
            }
        }
        foreach (array_keys($limits) as $key) {
            RateLimiter::increment($key, self::SECONDS);
        }
    }
}
