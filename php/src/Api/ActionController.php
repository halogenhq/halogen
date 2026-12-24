<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Action\ActionKind;
use Halogen\Ai\ProgramEntry;
use Halogen\Ai\Server;
use Halogen\PanelDefinition;
use Halogen\Records\NothingToRunOn;
use Halogen\Records\ProgramActions;
use Halogen\Records\Selection;
use Halogen\Schema\AcceptedRun;
use Halogen\Schema\ActionRunResult;
use Halogen\Schema\PanelActionResult;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class ActionController
{
    public function __construct(private ProgramActions $actions, private PanelDefinition $panel) {}

    public function ofResource(Request $request, ApiCall $call, string $action): Response
    {
        return $call->write(function () use ($request, $call, $action): JsonResponse {
            $body = ApiCall::body($request);
            $input = function () use ($body): array {
                ApiCall::refuseOthers($body, ['selection', 'input']);

                return ApiCall::object($body, 'input');
            };
            try {
                $ran = $this->actions->ready($call->at, $action, fn (): Selection => Selection::of($body['selection'] ?? null), $input, EntityTag::versions($request))->run();
            } catch (NothingToRunOn $nothing) {
                if (! $nothing->isEmpty || $nothing->kind !== ActionKind::Bulk) {
                    throw $nothing;
                }
                $input();
                $ran = new ActionRunResult(null, []);
            }
            if (! is_string($ran)) {
                return new JsonResponse($ran, headers: ['Cache-Control' => 'no-store']);
            }
            $url = url(ApiRoutes::root($request)."/runs/{$ran}");

            return new JsonResponse(new AcceptedRun($url), 202, ['Location' => $url, 'Cache-Control' => 'no-store']);
        });
    }

    public function ofPanel(Request $request, string $action): JsonResponse
    {
        $body = ApiCall::body($request);

        return new JsonResponse(new PanelActionResult($this->actions->ofPanel(ProgramEntry::of($request), $this->panel->programs->actionsOf(Server::Api), $action, function () use ($body): array {
            ApiCall::refuseOthers($body, ['input']);

            return ApiCall::object($body, 'input');
        })), headers: ['Cache-Control' => 'no-store']);
    }
}
