<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Http\SafeUrl;
use Halogen\Tenancy\TenantSettings;
use Illuminate\Contracts\Auth\Authenticatable;
use InvalidArgumentException;

/**
 * What a panel's builder says of its requests.
 *
 * @internal
 */
trait SetsServing
{
    private readonly Serving $serving;

    /**
     * The host that the panel answers on, such as `warehouse.example.com`, with `path()` under it. It answers on every host
     * of the application, unless set.
     */
    public function domain(string $domain): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->serving->domain = TenantSettings::isHost($domain)
            ? $domain
            : throw new InvalidArgumentException("The panel's domain [{$domain}] is no host, such as `warehouse.example.com`.");

        return $this;
    }

    /** Where the panel's own path and its logo lead, in place of a home dashboard. */
    public function homeUrl(string $url): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->serving->homeUrl = SafeUrl::isSafe($url)
            ? $url
            : throw new InvalidArgumentException("The panel's home [{$url}] is neither a relative URL nor one whose scheme is http or https.");

        return $this;
    }

    /**
     * Leads each user from the panel's own path, or their tenant's, to a page of the panel:
     *
     *     ->homeUrlUsing(fn (User $user) => OrderResource::indexUrl())
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser): ?string  $url  Null shows the panel's empty dashboard.
     */
    public function homeUrlUsing(Closure $url): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        /** @var Closure(Authenticatable): ?string $url */
        $this->serving->homeUrl = $url;

        return $this;
    }

    /** @param list<string> $middleware What runs on every request of the panel, once its session is open and its language set. */
    public function middleware(array $middleware): self
    {
        $this->serving->middleware = [...$this->serving->middleware, ...$middleware];

        return $this;
    }

    /** @param list<string> $middleware What runs for the users whom the panel lets in, before it asks for a verified address. */
    public function authMiddleware(array $middleware): self
    {
        $this->serving->authMiddleware = [...$this->serving->authMiddleware, ...$middleware];

        return $this;
    }

    /**
     * What the toast of a request that failed with the status says. A policy's own message comes before it.
     *
     * @param  int  $status  An error's, such as 413. The fields show the errors of a 422 themselves.
     * @param  string  $title  English, which the `lang` files may translate.
     */
    public function errorNotification(int $status, string $title, ?string $body = null): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        if ($status < 400 || $status > 599 || $status === 422) {
            throw new InvalidArgumentException("errorNotification(): no toast tells of the status [{$status}]. Name an error's, other than 422.");
        }
        $this->serving->errors[$status] = [$title, $body];

        return $this;
    }

    /** Answers a save that failed with the error page, in place of a toast on the page that sent it. */
    public function withoutErrorNotifications(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->serving->hasErrorNotifications = false;

        return $this;
    }
}
