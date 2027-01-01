<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Cluster;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use Illuminate\Support\Facades\Event;
use LogicException;

/**
 * Sends the application's events to the addresses that the panel's users add, shows each delivery, and shows the calls that
 * the application receives. The application's gate says who sees them, as `viewWebhooks`, and who changes them, as
 * `manageWebhooks`.
 */
final class Webhooks implements Plugin
{
    /** The event that Send test sends. */
    public const string TEST = 'ping';

    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    /** @var array<string, class-string<SendsWebhook>> By their names. */
    public private(set) array $events = [];

    /** @var array<string, Sender> By their names. */
    public private(set) array $senders = [];

    /** @var list<string> */
    public private(set) array $privateHosts = [];

    public private(set) int $tries = 5;

    /** Null keeps a webhook on however many of its deliveries fail. */
    public private(set) ?int $disableAfter = 10;

    private int $retention = 30;

    private bool $isAcrossTenants = false;

    public static function make(): self
    {
        return new self;
    }

    /** @param list<class-string<SendsWebhook>> $events The application's events that a webhook may ask for. */
    public function events(array $events): self
    {
        foreach ($events as $event) {
            $name = $event::webhookName();
            if ($name === '' || $name === self::TEST || isset($this->events[$name])) {
                throw new LogicException("[{$event}] needs a webhookName() of its own: [{$name}] is ".($name === '' ? 'empty.' : 'taken.'));
            }
            $this->events[$name] = $event;
        }

        return $this;
    }

    /**
     * Shows the calls that the application receives, on a page of their own.
     *
     * @param  list<Sender>  $senders
     */
    public function senders(array $senders): self
    {
        foreach ($senders as $sender) {
            if (isset($this->senders[$sender->name])) {
                throw new LogicException("Two senders are named [{$sender->name}].");
            }
            $this->senders[$sender->name] = $sender;
        }

        return $this;
    }

    /**
     * Lets a webhook's address have one of these hosts, which may be private and use `http`, as an intranet's may.
     *
     * @param  list<string>  $hosts
     */
    public function privateHosts(array $hosts): self
    {
        $this->privateHosts = [...$this->privateHosts, ...$hosts];

        return $this;
    }

    /** How many times a delivery is tried, 5 by default. */
    public function tries(int $tries): self
    {
        $this->tries = $tries >= 1 ? $tries : throw new LogicException('tries() takes one at least.');

        return $this;
    }

    /** Turns a webhook off once so many deliveries in a row failed over at least a day, 10 by default. */
    public function disableAfter(int $failures): self
    {
        $this->disableAfter = $failures >= 1 ? $failures : throw new LogicException('disableAfter() takes one at least. withoutDisabling() keeps a webhook on.');

        return $this;
    }

    public function withoutDisabling(): self
    {
        $this->disableAfter = null;

        return $this;
    }

    /** How many days `halogen:prune` keeps the deliveries for, 30 by default. */
    public function retention(int $days): self
    {
        $this->retention = $days >= 1 ? $days : throw new LogicException('retention() takes one day at least.');

        return $this;
    }

    /** Shows the received calls in a panel with tenants, in each, since Spatie's table names no tenant. */
    public function acrossTenants(): self
    {
        $this->isAcrossTenants = true;

        return $this;
    }

    /** @param class-string<Cluster> $cluster Holds the pages. */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    /** Files the pages in another group of the sidebar than Webhooks. */
    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    public function id(): string
    {
        return 'webhooks';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel
            ->resources([EndpointResource::class, DeliveryResource::class, ...$this->senders === [] ? [] : [ReceivedCallResource::class]])
            ->onPrune('webhook deliveries', fn (): int => (int) Delivery::query()->where('created_at', '<', now()->subDays($this->retention))->delete())
            ->onBoot($this->boot(...));
    }

    /** @internal What the application calls an event, or null for one that it no longer declares. */
    public function labelOf(string $event): ?string
    {
        if ($event === self::TEST) {
            return __('A test');
        }

        return isset($this->events[$event]) ? $this->events[$event]::webhookLabel() : null;
    }

    private function boot(PanelInfo $panel): void
    {
        if ($panel->tenant !== null && $this->senders !== [] && ! $this->isAcrossTenants) {
            throw new LogicException("The [webhooks] plugin of the [{$panel->id}] panel: the panel has tenants, and the received calls belong to none. Call acrossTenants() if whoever sees them may see every tenant's, or leave out senders().");
        }
        foreach ($this->senders as $sender) {
            $sender->checkConfig();
        }
        $installed = app(Installed::class);
        $installed->add($panel->tenant !== null, $this);
        foreach ($this->events as $event) {
            if ($installed->claims($event)) {
                Event::listen($event, [QueueEvent::class, 'handle']);
            }
        }
    }
}
