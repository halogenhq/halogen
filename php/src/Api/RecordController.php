<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Http\EntityTag;
use Halogen\Records\ProgramRecords;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response;
use Symfony\Component\HttpFoundation\Response as BaseResponse;

/** @internal */
final readonly class RecordController
{
    public function __construct(private ProgramRecords $records) {}

    public function index(Request $request, ApiCall $call): JsonResponse
    {
        /** @var array<string, mixed> $asked */
        $asked = $request->query->all();

        return new JsonResponse($this->records->list($call->at, $asked, $request->path()), headers: ['Cache-Control' => 'private, no-cache']);
    }

    public function show(Request $request, ApiCall $call, string $record): BaseResponse
    {
        $found = $this->records->find($call->at, $record);
        $response = $call->record($found, $this->records->read($call->at, $found));
        $tag = $response->headers->get('ETag');

        return $tag !== null && EntityTag::isHeld($request, $tag)
            ? new Response('', 304, ['ETag' => $tag, 'Cache-Control' => 'private, no-cache'])
            : $response;
    }

    public function store(Request $request, ApiCall $call): BaseResponse
    {
        $record = $this->records->create($call->at, ApiCall::body($request));
        $response = $call->record($record, $this->records->readBack($call->at, $record), 201);
        $response->headers->set('Location', $call->at->addressOf($record));

        return $response;
    }

    public function update(Request $request, ApiCall $call, string $record): BaseResponse
    {
        return $call->write(function () use ($request, $call, $record): BaseResponse {
            $found = $this->records->find($call->at, $record);
            $saved = $this->records->update($call->at, $found, ApiCall::body($request), IfMatch::matching($request, ProgramRecords::key($found)));

            return $call->record($saved, $this->records->readBack($call->at, $saved));
        });
    }

    public function destroy(Request $request, ApiCall $call, string $record): BaseResponse
    {
        return $call->write(function () use ($request, $call, $record): Response {
            $found = $this->records->find($call->at, $record);
            $this->records->delete($call->at, $found, IfMatch::matching($request, ProgramRecords::key($found)));

            return new Response('', 204, ['Cache-Control' => 'no-store']);
        });
    }
}
