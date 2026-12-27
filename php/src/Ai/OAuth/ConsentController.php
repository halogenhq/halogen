<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Ai\Grant;
use Halogen\Ai\TokenOffer;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\AiScope;
use Halogen\Schema\ConsentResource;
use Halogen\Schema\ConsentScope;
use Halogen\Schema\OauthClientInfo;
use Halogen\Schema\OauthServer;
use Halogen\Schema\PageComponent;
use Halogen\Schema\PageError;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Str;
use Inertia\Inertia;
use Symfony\Component\HttpFoundation\Response;

/**
 * The page where a user chooses what an app may do as them.
 *
 * @internal
 */
final readonly class ConsentController
{
    // How long the user has to answer.
    private const int SECONDS = 600;

    public function __construct(private PanelDefinition $panel, private Doors $doors, private AuthorizationServer $server) {}

    /**
     * A client or a redirect URI that isn't trusted shows an error and sends the user nowhere. Any other wrong request goes
     * back to the client with its error.
     */
    public function show(Request $request): Response
    {
        try {
            $asked = Parameters::parse($request->server->getString('QUERY_STRING'));
        } catch (OAuthError $error) {
            abort(400, $error->getMessage());
        }
        $clientId = $asked->get('client_id');
        abort_if($clientId === '', 400, 'the request has no `client_id`');
        try {
            $client = $this->server->client($clientId);
        } catch (OAuthError $error) {
            return $this->refuseClient($request, $clientId, $error);
        }
        $redirectUri = $asked->get('redirect_uri');
        abort_unless(RedirectUri::isAmong($redirectUri, $client->redirect_uris), 400, 'The `redirect_uri` isn\'t one that the client registered.');
        $user = $this->user();
        $doors = $this->doors->of($user);
        try {
            $pending = AuthorizationRequest::check($asked, $client, $redirectUri, array_map(fn (Door $door): string => $door->url, $doors));
        } catch (OAuthError $error) {
            return $this->sendBack($request, $redirectUri, $asked->get('state'), ['error' => $error->error, 'error_description' => $error->getMessage()]);
        }
        $door = array_find($doors, fn (Door $door): bool => $door->url === $pending->resource) ?? abort(404);
        $key = UserKey::of($user);
        $consent = $this->server->consent($key, $client, $door->server);
        $offer = app(TokenOffer::class, ['server' => $door->server]);
        if ($consent !== null) {
            $within = $door->narrow($pending->grant->inTenants($consent->tenants));
            // No client gets more than the user's role is offered now.
            if ($door->isReachedBy($consent) && $within->isWithin($consent) && array_diff(self::names($within->scopes()), self::names($offer->scopes())) === []) {
                return $this->authorize($request, $key, $client, $pending, $within);
            }
        }
        $granted = $this->server->granted($key, $client);
        $id = Str::random(40);
        Cache::put($this->pendingKey($request, $id), $pending->toArray(), self::SECONDS);
        $response = Inertia::render(PageComponent::OAuthAuthorize->value, $this->props($id, $client, $pending, $door, $offer, $consent, $granted))->toResponse($request);
        // No other site frames the page to trick a click.
        $response->headers->add(['Cache-Control' => 'no-store', 'X-Frame-Options' => 'DENY', 'Content-Security-Policy' => "frame-ancestors 'none'"]);

        return $response;
    }

    public function store(Request $request, PasswordConfirmation $confirmation): Response
    {
        $isText = ['string'];
        /** @var array{request: string, allow: bool, scopes?: list<string>, resources?: list<string>, tenants?: list<string>} $answer */
        $answer = $request->validate([
            'request' => ['required', 'string'],
            'allow' => ['required', 'boolean'],
            'scopes' => ['array', 'list'],
            'scopes.*' => $isText,
            'resources' => ['array', 'list'],
            'resources.*' => $isText,
            'tenants' => ['array', 'list'],
            'tenants.*' => $isText,
        ]);
        $allows = $request->boolean('allow');
        if ($allows) {
            $confirmation->check($request);
        }
        $pending = $this->take($request, $answer['request']);
        if ($pending === null) {
            $expired = Catalog::current()->message('oauth.consent.expired');

            return $this->errorPage($request, Response::HTTP_BAD_REQUEST, $expired, $expired);
        }
        $user = $this->user();
        // The user may have left the tenant since the page showed.
        $door = $this->doors->at($user, $pending->resource);
        $grant = $door === null || ! $allows ? null : $this->chosen($pending->grant, app(TokenOffer::class, ['server' => $door->server]), $answer['scopes'] ?? [], $answer['resources'] ?? [], $answer['tenants'] ?? []);
        // An answer that leaves out the tenant whose URL the client asked for gives it nothing there.
        if ($door === null || $grant === null || $door->narrow($grant)->isEmpty()) {
            return $this->sendBack($request, $pending->redirectUri, $pending->state, ['error' => 'access_denied']);
        }
        try {
            $client = $this->server->knownClient($pending->clientId);
        } catch (OAuthError $error) {
            return $this->refuseClient($request, $pending->clientId, $error);
        }
        $key = UserKey::of($user);
        $this->server->allow($key, $client, $door->server, $grant);

        return $this->authorize($request, $key, $client, $pending, $door->narrow($grant));
    }

    /**
     * @param  list<Grant>  $granted  What the client may do already, at each server.
     * @return array<string, mixed>
     */
    private function props(string $id, Client $client, AuthorizationRequest $pending, Door $door, TokenOffer $offer, ?Grant $consent, array $granted): array
    {
        $scopes = array_values(array_filter($offer->scopes(), fn (AiScope $scope): bool => in_array($scope, $pending->grant->scopes(), true)));
        $resources = array_map(fn (Resource $resource): ConsentResource => new ConsentResource($resource->navigationLabel(), $resource->slug()), array_values($offer->resources()));
        $named = [];
        foreach ($pending->grant->abilities() as $ability) {
            $named[] = explode(':', $ability, 2)[1] ?? null;
        }

        return [
            'client' => new OauthClientInfo($client->is_registered ? Client::hostOf($pending->redirectUri) : $client->host(), $client->name, $client->client_uri ?? Absent::Property, $client->logo_uri ?? Absent::Property),
            'isStepUp' => $granted !== [],
            'redirectUri' => $pending->redirectUri,
            'request' => $id,
            'resources' => $resources,
            'scopes' => array_map(fn (AiScope $scope): ConsentScope => new ConsentScope(
                array_any($granted, fn (Grant $grant): bool => in_array($scope, $grant->scopes(), true)),
                Catalog::current()->message("oauth.scopes.{$scope->value}"),
                $scope,
            ), $scopes),
            'selectedResources' => array_values(array_unique(array_filter($named, is_string(...)))),
            'server' => new OauthServer($door->label(), $door->url),
            'url' => $this->panel->url('oauth/authorize'),
            ...($this->panel->tenant === null ? [] : ['tenantOptions' => $offer->tenantOptions()]),
            ...($consent?->tenants === null ? [] : ['selectedTenants' => array_values(array_intersect(array_map(strval(...), array_keys($offer->tenants())), $consent->tenants))]),
        ];
    }

    /**
     * Never more than the client asked for and the user is offered, which a forged answer may name.
     *
     * @param  list<string>  $scopes
     * @param  list<string>  $resources
     * @param  list<string>  $tenants
     */
    private function chosen(Grant $asked, TokenOffer $offer, array $scopes, array $resources, array $tenants): Grant
    {
        $grant = $asked->onlyScopes(array_values(array_intersect(self::names($offer->scopes()), $scopes)));
        if ($resources !== []) {
            $grant = $grant->within(array_values(array_intersect(array_map(strval(...), array_keys($offer->resources())), $resources)));
        }

        return $tenants === [] ? $grant : $grant->inTenants(array_values(array_intersect(array_map(strval(...), array_keys($offer->tenants())), $tenants)));
    }

    private function authorize(Request $request, UserKey $user, Client $client, AuthorizationRequest $asked, Grant $grant): Response
    {
        return $this->sendBack($request, $asked->redirectUri, $asked->state, ['code' => $this->server->issueCode($user, $client, $asked, $grant)]);
    }

    /**
     * Nothing else leaves the panel here, whatever a store holds.
     *
     * @param  array<string, string>  $answer
     */
    private function sendBack(Request $request, string $redirectUri, string $state, array $answer): Response
    {
        abort_unless(RedirectUri::isOne($redirectUri), 400);
        $url = RedirectUri::answer($redirectUri, $state, $this->panel->serverUrl(), $answer);
        // A visit can't follow a redirect to another site.
        $response = $request->inertia() ? Inertia::location($url) : redirect()->away($url, 303);
        $response->headers->set('Cache-Control', 'no-store');

        return $response;
    }

    // The page names the host of a client whose ID is its document's URL.
    private function refuseClient(Request $request, string $clientId, OAuthError $error): Response
    {
        $host = str_starts_with($clientId, 'https://') ? Client::hostOf($clientId) : '';
        [$status, $key] = match (true) {
            $error->error === 'temporarily_unavailable' => [Response::HTTP_SERVICE_UNAVAILABLE, 'oauth.consent.unreachable'],
            $host !== '' => [Response::HTTP_BAD_REQUEST, 'oauth.consent.unreadable'],
            default => [Response::HTTP_BAD_REQUEST, 'oauth.consent.unknown'],
        };

        return $this->errorPage($request, $status, $error->getMessage(), Catalog::current()->message($key, ['host' => $host]));
    }

    private function errorPage(Request $request, int $status, string $message, string $description): Response
    {
        return Inertia::render(PageComponent::Error->value, ['error' => new PageError($message, $status), 'description' => $description])
            ->toResponse($request)->setStatusCode($status);
    }

    // In the cache and not the session, which another request that ends later would write without it. No other user, session
    // or panel answers it, and the hash keeps the session's ID out of the cache.
    private function pendingKey(Request $request, string $id): string
    {
        return 'halogen.oauth.request:'.hash('sha256', serialize([$this->panel->id, Auth::id(), $request->session()->getId(), $id]));
    }

    private function take(Request $request, string $id): ?AuthorizationRequest
    {
        $key = $this->pendingKey($request, $id);
        /** @var array{clientId: string, redirectUri: string, codeChallenge: string, grant: list<string>, resource: string, state: string}|null $kept */
        $kept = Cache::get($key);
        // The read and the removal are two steps, so the mark that one request alone can add decides who answers.
        if ($kept === null || ! Cache::add("{$key}:answered", true, self::SECONDS)) {
            return null;
        }
        Cache::forget($key);

        return AuthorizationRequest::fromArray($kept);
    }

    private function user(): Authenticatable
    {
        return Auth::user() ?? abort(401);
    }

    /**
     * @param  list<AiScope>  $scopes
     * @return list<string>
     */
    private static function names(array $scopes): array
    {
        return array_map(fn (AiScope $scope): string => $scope->value, $scopes);
    }
}
