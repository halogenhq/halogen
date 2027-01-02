<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Assistant\Conversations;
use Halogen\Assistant\UndoOrigin;
use Halogen\Broadcasting\WriteAnnouncer;
use Halogen\Http\Catalog;
use Halogen\Http\RecordWriter;
use Halogen\Http\SavedRecord;
use Halogen\Http\StaleRecord;
use Halogen\Http\Undo;
use Halogen\Http\Undos;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Status;
use Halogen\Schema\UndoneRun;
use Halogen\Stores\StoredRecord;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Illuminate\Database\QueryException;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Response;
use Inertia\Inertia;
use Symfony\Component\HttpKernel\Exception\HttpException;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;
use Throwable;

/**
 * Takes a run back from its toast. Each record is asked about again, and one that changed since keeps the change.
 *
 * @internal
 */
final readonly class UndoController
{
    /** As many as a bulk action's toast gives. */
    private const int MAX_REASONS = 3;

    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        private PanelResources $resources,
        private Undos $undos,
        private RecordWriter $writer,
        private SavedRecord $saved,
        private WriteAnnouncer $announcer,
        private Conversations $conversations,
        #[RouteParameter('resource')] string $resource,
        #[RouteParameter('token')] private string $token,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function store(): RedirectResponse
    {
        [$undos, $ends, $call] = $this->undos->claim($this->resource, $this->token);
        $written = $reasons = [];
        $kept = $refused = 0;
        $undone = null;
        $run = function () use ($undos, $call, &$written, &$kept, &$refused, &$reasons, &$undone): void {
            foreach ($undos as $undo) {
                try {
                    $written[] = $this->writer->undo($this->resource, $undo);
                } catch (StaleRecord) {
                    $kept++;
                } catch (Throwable $failure) {
                    self::isRefusal($failure) || throw $failure;
                    $refused++;
                    $reasons[] = self::reason($failure);
                }
            }
            $undone = $call === null ? null : $this->conversations->undid($call, new UndoneRun($kept, $refused, count($written)));
        };
        try {
            $this->announcer->gather(fn () => UndoOrigin::marking($call, fn () => StoredRecord::connection($this->resource)->transaction($run)));
        } catch (Throwable $failure) {
            $isKept = $this->undos->giveBack($this->resource, $this->token, $undos, $ends, $call);
            report($failure);

            throw new HttpException(500, previous: $failure, headers: $isKept ? ['Halogen-Undo' => 'kept'] : []);
        }
        if ($undone !== null) {
            Inertia::flash('undone', json_decode((string) json_encode($undone, JSON_THROW_ON_ERROR), true));
        }
        if (count($written) === 1 && count($undos) === 1) {
            $this->saved->told($this->resource, $undos[0]->previous === null ? 'resources.notifications.restored' : 'actions.undo.change_undone', $written[0]);
        } else {
            $this->summary(count($written), $kept, $refused, array_filter($reasons, is_string(...)))->send();
        }

        return redirect()->back(fallback: $this->resources->url($this->resource, 'index'));
    }

    /** The toast closed, so nothing offers the undo any more. */
    public function destroy(): Response
    {
        $this->undos->claim($this->resource, $this->token);

        return response()->noContent();
    }

    /** @param array<string> $reasons Those of the refusals that say more than that the user may not. */
    private function summary(int $written, int $kept, int $refused, array $reasons): Notification
    {
        $given = array_slice(array_unique($reasons), 0, self::MAX_REASONS);
        $unexplained = $refused - count(array_intersect($reasons, $given));
        $catalog = Catalog::current();
        $toast = Notification::make($catalog->message($written === 0 ? 'actions.undo.nothing' : 'actions.undo.undone'))->status(match (true) {
            $written === 0 => Status::Danger,
            $kept + $refused > 0 => Status::Warning,
            default => Status::Success,
        });
        $lines = array_map(
            fn (int $count, string $key): string => $catalog->choice($key, $count, ['label' => $count === 1 ? $this->resource->modelLabel() : $this->resource->pluralModelLabel()]),
            array_filter([$kept, $unexplained]),
            array_intersect_key(['actions.undo.kept', 'actions.undo.refused'], array_filter([$kept, $unexplained])),
        );
        array_push($lines, ...$given);

        return $lines === [] ? $toast : $toast->body(implode(' ', $lines));
    }

    private static function reason(Throwable $refusal): ?string
    {
        return $refusal instanceof HttpExceptionInterface && ! in_array($refusal->getStatusCode(), [403, 404], true) && $refusal->getMessage() !== '' ? $refusal->getMessage() : null;
    }

    /** What the user can't change about one record, which leaves the others theirs to take back. */
    private static function isRefusal(Throwable $failure): bool
    {
        return $failure instanceof ModelNotFoundException || $failure instanceof AuthorizationException
            || $failure instanceof HttpExceptionInterface && $failure->getStatusCode() < 500
            // Another record took the value back, or the one that it names is gone.
            || $failure instanceof QueryException && str_starts_with((string) $failure->getCode(), '23');
    }
}
