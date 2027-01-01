<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Exception;
use LogicException;
use Spatie\WebhookClient\Jobs\ProcessWebhookJob;
use Spatie\WebhookClient\Models\WebhookCall;

/** A system whose calls the application receives through Spatie's webhook client, which its configuration names. */
final class Sender
{
    public private(set) string $label;

    /** @var list<string> */
    public private(set) array $searchableAt = [];

    private ?string $eventAt = null;

    private function __construct(public readonly string $name)
    {
        $this->label = $name;
    }

    /** @param string $name As `config/webhook-client.php` has it. */
    public static function make(string $name): self
    {
        return new self($name);
    }

    /** What the panel calls the sender, in place of its name. */
    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /** Where the JSON holds the event's name, such as `type` or `data.event`. */
    public function eventAt(string $path): self
    {
        $this->eventAt = $path;

        return $this;
    }

    /** @param list<string> $paths The places of the JSON that the list searches, such as `order.number`. */
    public function searchableAt(array $paths): self
    {
        $this->searchableAt = [...$this->searchableAt, ...$paths];

        return $this;
    }

    /**
     * @internal
     *
     * @param  array<array-key, mixed>  $payload
     */
    public function eventOf(array $payload): ?string
    {
        $event = $this->eventAt === null ? null : data_get($payload, $this->eventAt);

        return $event === null || is_string($event) ? $event : (json_encode($event) ?: null);
    }

    /** @internal */
    public function checkConfig(): void
    {
        $model = $this->config()['webhook_model'];
        if ((new $model)->getTable() !== (new WebhookCall)->getTable()) {
            throw new LogicException("The sender [{$this->name}] keeps its calls in a table of its own, and the plugin lists those of Spatie's.");
        }
    }

    /** @internal */
    public function callOf(int $id): ?WebhookCall
    {
        return $this->config()['webhook_model']::query()->find($id);
    }

    /** @internal Queues the sender's job for the call, as Spatie's package does when it receives one. */
    public function process(WebhookCall $call): void
    {
        try {
            $job = new ($this->config()['process_webhook_job'])($call);
            $call->clearException();
            dispatch($job);
        } catch (Exception $error) {
            $call->saveException($error);

            throw $error;
        }
    }

    /** @return array{webhook_model: class-string<WebhookCall>, process_webhook_job: class-string<ProcessWebhookJob>} */
    private function config(): array
    {
        /** @var array<array{name: string, webhook_model: class-string<WebhookCall>, process_webhook_job: class-string<ProcessWebhookJob>}> $configs */
        $configs = config('webhook-client.configs', []);

        return array_find($configs, fn (array $config): bool => $config['name'] === $this->name)
            ?? throw new LogicException("config/webhook-client.php names no sender [{$this->name}].");
    }
}
