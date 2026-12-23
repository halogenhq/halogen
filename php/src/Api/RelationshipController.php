<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Records\ProgramRelations;
use Halogen\Schema\ActionRunResult;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response;
use Illuminate\Validation\ValidationException;

/** @internal */
final readonly class RelationshipController
{
    public function __construct(private ProgramRelations $relations) {}

    public function store(Request $request, ApiCall $call, string $record, string $relation): Response
    {
        $managed = $this->relations->bound($call->at, $record, $relation);
        $body = ApiCall::body($request);
        ApiCall::refuseOthers($body, ['keys', 'input']);
        $this->relations->link($managed, self::keys($body), ApiCall::object($body, 'input'));

        return new Response('', 204, ['Cache-Control' => 'no-store']);
    }

    public function destroy(Request $request, ApiCall $call, string $record, string $relation): JsonResponse
    {
        $managed = $this->relations->bound($call->at, $record, $relation);
        $body = ApiCall::body($request);
        ApiCall::refuseOthers($body, ['keys']);

        return new JsonResponse(new ActionRunResult(null, $this->relations->unlink($managed, self::keys($body))), headers: ['Cache-Control' => 'no-store']);
    }

    /**
     * @param  array<string, mixed>  $body
     * @return non-empty-list<string>
     *
     * @throws ValidationException
     */
    private static function keys(array $body): array
    {
        $keys = $body['keys'] ?? null;
        if (! is_array($keys) || $keys === [] || ! array_is_list($keys) || ! array_all($keys, fn (mixed $key): bool => is_int($key) || is_string($key))) {
            throw ValidationException::withMessages(['keys' => 'Name the records by their keys.']);
        }

        /** @var non-empty-list<int|string> $keys */
        return array_values(array_unique(array_map(strval(...), $keys)));
    }
}
