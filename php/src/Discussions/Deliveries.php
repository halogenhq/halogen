<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\Http\Catalog;
use Halogen\Notification;
use Halogen\NotificationAction;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Schema\Icon;
use Halogen\Transfers\Origin;
use Halogen\Transfers\PanelSession;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;
use Illuminate\Contracts\Translation\HasLocalePreference;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Traits\Localizable;
use LogicException;

/**
 * Brings a message to a user who may still read its discussion by then. Anyone else gets nothing.
 *
 * @internal
 */
final readonly class Deliveries
{
    use Localizable;

    public function __construct(private PanelSession $session, private Panels $panels, private Container $container) {}

    public function store(Delivery $delivery): void
    {
        $this->reach($delivery, function (Model&Authenticatable $user, string $title, DiscussionContext $context) use ($delivery): void {
            Notification::make($title)
                ->icon(Icon::MessageCircle)
                ->body($delivery->excerpt)
                ->actions([NotificationAction::make(Catalog::current()->message('discussions.notifications.open'))->url($context->link)])
                ->sendToDatabase($user);
        });
        if (in_array($delivery->reason, $this->panels->get($delivery->panel)->collaboration->discussionMail, true)) {
            SendDiscussionEmail::dispatch($delivery);
        }
    }

    public function mail(Delivery $delivery): void
    {
        $this->reach($delivery, function (Model&Authenticatable $user, string $title, DiscussionContext $context) use ($delivery): void {
            if (! $this->container->make(Mutes::class)->isMuted($user)) {
                Mail::to($user)->send(new DiscussionEmail($title, $delivery->excerpt, url($context->link), $this->profileUrl()));
            }
        });
    }

    /** Where the user turns the emails off. */
    private function profileUrl(): ?string
    {
        $panel = $this->container->make(PanelDefinition::class);
        $profile = $panel->accounts->profile;
        if ($profile === null || ! $panel->collaboration->switchesMail()) {
            return null;
        }
        $resources = $this->container->make(PanelResources::class);

        return url($resources->url($resources->get($profile), 'index'));
    }

    /** @param callable(Model&Authenticatable, string, DiscussionContext): void $deliver Runs as the user, in their language. */
    private function reach(Delivery $delivery, callable $deliver): void
    {
        $at = new Origin($delivery->panel, $delivery->user, $delivery->resource, $delivery->tenant, null, null, null, null, $delivery->locale, $delivery->timezone);
        try {
            $this->session->resume($at, function (mixed $resource, Authenticatable $user) use ($delivery, $deliver): void {
                $context = $this->container->make(DiscussionAccess::class)->at($delivery->type, $delivery->key);
                if ($context === null) {
                    return;
                }
                if (! $user instanceof Model) {
                    throw new LogicException('A discussion tells users that are Eloquent models.');
                }
                $locale = $user instanceof HasLocalePreference ? $user->preferredLocale() : null;
                $this->withLocale($locale ?? $this->container->make(PanelDefinition::class)->languages->locale, function () use ($delivery, $user, $context, $deliver): void {
                    $key = $delivery->reason === DiscussionReason::Mention ? 'discussions.notifications.mentioned' : 'discussions.notifications.replied';
                    $deliver($user, Catalog::current()->message($key, ['name' => $delivery->author, 'title' => $context->title]), $context);
                });
            });
        } catch (AuthorizationException) {
        }
    }
}
