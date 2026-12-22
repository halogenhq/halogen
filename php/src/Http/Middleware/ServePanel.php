<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Hands the panel to what runs further in.
 *
 * @internal
 */
final readonly class ServePanel
{
    public function __construct(private Panels $panels) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next, string $id): Response
    {
        app()->instance(PanelDefinition::class, $this->panels->get($id));

        return $next($request);
    }
}
