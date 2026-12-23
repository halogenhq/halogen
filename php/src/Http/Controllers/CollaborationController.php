<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Collaboration\DocumentAccess;
use Halogen\Collaboration\DraftRelay;
use Halogen\Collaboration\Drafts;
use Halogen\Collaboration\Yjs\InvalidUpdate;
use Halogen\Collaboration\Yjs\Nesting;
use Halogen\Collaboration\Yjs\Update;
use Halogen\Http\RecordQuery;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\CollaborationAccepted;
use Halogen\Schema\CollaborationSync;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

/**
 * Syncs a collaborative field's document with its draft.
 *
 * @internal
 */
final readonly class CollaborationController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(PanelResources $resources, private DocumentAccess $documents, private Drafts $drafts, #[RouteParameter('resource')] string $resource)
    {
        $this->resource = $resources->get($resource);
    }

    public function show(Request $request, string $record, string $field): JsonResponse
    {
        $document = $this->documents->join($this->resource, RecordQuery::ofRoute($this->resource, $record, isInTrash: false), $field);
        $vector = $request->query->has('state_vector') ? Update::vector(self::bytes($request->query('state_vector'))) : [];
        $state = $this->drafts->find($document)?->state->since($vector);

        return self::answer(new CollaborationSync($state === null ? null : base64_encode($state->encode())));
    }

    public function store(Request $request, DraftRelay $relay, string $record, string $field): JsonResponse
    {
        $document = $this->documents->join($this->resource, RecordQuery::ofRoute($this->resource, $record, isInTrash: false), $field);
        $update = Update::decode(self::bytes($request->input('update')));
        if (! Nesting::isBounded($update)) {
            throw new InvalidUpdate;
        }
        $isAccepted = $request->boolean('initial')
            ? $this->drafts->create($document, $update)
            : $this->drafts->change($document, fn (): Update => $update) !== null;
        if ($isAccepted) {
            $relay->send($document, $update, toOthers: true);
        }

        return self::answer(new CollaborationAccepted($isAccepted));
    }

    private static function bytes(mixed $encoded): string
    {
        $bytes = is_string($encoded) ? base64_decode($encoded, true) : false;

        return $bytes === false ? throw new InvalidUpdate : $bytes;
    }

    private static function answer(CollaborationSync|CollaborationAccepted $answer): JsonResponse
    {
        return response()->json($answer)->header('Cache-Control', 'no-store');
    }
}
