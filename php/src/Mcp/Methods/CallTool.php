<?php

declare(strict_types=1);

namespace Halogen\Mcp\Methods;

use Halogen\Ai\Program;
use Halogen\Ai\ProgramEntry;
use Halogen\Ai\Tools\Approval;
use Halogen\Ai\Tools\Seals;
use Halogen\Ai\Tools\Tool;
use Halogen\Ai\Tools\Toolbox;
use Halogen\Ai\Tools\ToolError;
use Halogen\Events\AuthorizationDenied;
use Halogen\Mcp\CallLimits;
use Halogen\Mcp\ClientCapabilities;
use Halogen\Mcp\Confirmation;
use Halogen\Mcp\Middleware\ChallengeScope;
use Halogen\Mcp\ScreenDocument;
use Halogen\Mcp\ScreenTool;
use Halogen\Mcp\Tasks;
use Halogen\Mcp\ToolAnswer;
use Halogen\PanelDefinition;
use Halogen\Records\InsufficientScope;
use Halogen\Support\Dispatch;
use Illuminate\Http\Request;
use Laravel\Mcp\Enums\ErrorCode;
use Laravel\Mcp\Exceptions\JsonRpcException;
use Laravel\Mcp\Server\Contracts\Method;
use Laravel\Mcp\Server\ServerContext;
use Laravel\Mcp\Transport\JsonRpcRequest;
use Laravel\Mcp\Transport\JsonRpcResponse;
use Throwable;

/** @internal */
final readonly class CallTool implements Method
{
    public function __construct(private Request $http, private PanelDefinition $panel, private CallLimits $limits) {}

    public function handle(JsonRpcRequest $request, ServerContext $context): JsonRpcResponse
    {
        $name = $request->get('name');
        $name = is_string($name) ? $name : '';
        $isScreen = $name === ScreenTool::NAME && ClientCapabilities::of($request)->drawsScreens($this->http) && ScreenDocument::isServed($this->panel);
        $tool = $isScreen ? null : Tool::tryFrom($name) ?? throw new JsonRpcException("Unknown tool: {$name}", ErrorCode::INVALID_PARAMS->value, $request->id);
        $program = ProgramEntry::of($this->http);
        try {
            $this->limits->count($program, $tool?->writes() ?? false);
            $sent = $request->get('arguments');

            return JsonRpcResponse::result($request->id, $tool === null ? new ScreenTool($program, $this->panel)->call(is_array($sent) ? $sent : []) : $this->answer($request, $program, $tool));
        } catch (Throwable $failure) {
            $error = ToolError::of($failure) ?? throw $failure;
        }
        if ($failure instanceof InsufficientScope) {
            ChallengeScope::lacks($this->http, $failure->scope);
        } elseif ($error->error === 'forbidden') {
            Dispatch::event(AuthorizationDenied::of($this->panel, $program->user, $this->http));
        }

        return JsonRpcResponse::result($request->id, ToolAnswer::ofError($error));
    }

    /** @return array<string, mixed> */
    private function answer(JsonRpcRequest $request, Program $program, Tool $tool): array
    {
        $seals = app(Seals::class, ['program' => $program]);
        $sent = $request->get('arguments');
        $confirmation = new Confirmation($request, $seals, $tool, is_array($sent) ? $sent : []);
        $reply = app(Toolbox::class, ['program' => $program])->call($tool, $confirmation->arguments(), Approval::ofDestroying($confirmation->isGiven(...)));
        $client = ClientCapabilities::of($request);
        if ($reply->proposal !== null) {
            $question = $client->question($reply->proposal);

            return [
                'resultType' => 'input_required',
                'content' => [],
                'requestState' => $confirmation->ask($reply->proposal, $question),
                'inputRequests' => [Confirmation::FIELD => ['method' => 'elicitation/create', 'params' => $question]],
            ];
        }

        return $reply->run !== null && $client->followsTasks()
            ? app(Tasks::class, ['program' => $program, 'seals' => $seals])->start($reply->run, $reply->label)
            : ToolAnswer::of($reply);
    }
}
