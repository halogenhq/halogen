<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Dialect;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Database\Eloquent\Builder;
use Spatie\WebhookClient\Models\WebhookCall;

/**
 * The calls that Spatie's webhook client stored.
 *
 * @extends RecordStore<ReceivedCall>
 *
 * @implements FindsRecords<ReceivedCall>
 */
final class ReceivedCalls extends RecordStore implements FindsRecords
{
    protected string $model = ReceivedCall::class;

    public function __construct(private readonly Webhooks $plugin) {}

    public function records(SourceQuery $query): SourcePage
    {
        $calls = WebhookCall::query();
        if ($query->search !== null && ! $this->search($calls, $query->search)) {
            return new SourcePage([], 0);
        }
        $name = $query->filters['name'] ?? null;
        if (is_string($name)) {
            $calls->where('name', $name);
        }
        $status = $query->filters['status'] ?? null;
        if (is_string($status)) {
            $status === ReceivedCallStatus::Failed->value ? $calls->whereNotNull('exception') : $calls->whereNull('exception');
        }
        $total = $calls->count();
        foreach ($query->sort as $column => $direction) {
            $calls->orderBy($column, $direction);
        }

        return new SourcePage($calls->offset($query->offset())->limit($query->perPage)->get()->map($this->received(...)), $total);
    }

    public function sortable(Columns $call): array
    {
        return [$call->id, $call->created_at];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function filterable(): array
    {
        return ['name', 'status'];
    }

    public function find(string $key): ?ReceivedCall
    {
        $id = filter_var($key, FILTER_VALIDATE_INT);
        $call = $id === false ? null : WebhookCall::query()->find($id);

        return $call === null ? null : $this->received($call);
    }

    /**
     * Narrows the calls to those that hold the text in a place that their sender names, or returns false where none names one.
     *
     * @param  Builder<WebhookCall>  $calls
     */
    private function search(Builder $calls, string $search): bool
    {
        $senders = array_filter($this->plugin->senders, fn (Sender $sender): bool => $sender->searchableAt !== []);
        $calls->where(function (Builder $places) use ($senders, $search): void {
            foreach ($senders as $sender) {
                foreach ($sender->searchableAt as $path) {
                    $places->orWhere(function (Builder $call) use ($sender, $path, $search): void {
                        Dialect::whereContains($call->where('name', $sender->name), 'payload->'.str_replace('.', '->', $path), $search);
                    });
                }
            }
        });

        return $senders !== [];
    }

    private function received(WebhookCall $call): ReceivedCall
    {
        $sender = $this->plugin->senders[$call->name] ?? null;
        $payload = $call->payload ?? [];
        $error = $call->exception['message'] ?? null;

        return new ReceivedCall([
            'id' => (string) $call->id,
            'name' => $call->name,
            'sender' => $sender === null ? $call->name : __($sender->label),
            'is_known' => $sender !== null,
            'event' => $sender?->eventOf($payload),
            'status' => $call->exception === null ? ReceivedCallStatus::Received : ReceivedCallStatus::Failed,
            'payload' => $payload,
            'headers' => array_map(fn (mixed $values): string => implode(', ', (array) $values), $call->headers ?? []),
            'error' => $error,
            'created_at' => $call->created_at,
        ]);
    }
}
