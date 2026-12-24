<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Ai\OAuth\AuthorizationServer;
use Halogen\Ai\OAuth\UserKey;
use Halogen\Events\AccessTokenRevoked;
use Halogen\Events\AiClientRevoked;
use Halogen\Panels;
use Halogen\Support\Dispatch;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;

/**
 * The programs that act as a user, across the panels.
 *
 * @internal
 */
final readonly class ActingPrograms
{
    public function __construct(private Application $app, private Panels $panels, private AccessTokens $tokens) {}

    /** Ends the user's access tokens and connected clients in every panel, and says whether they had any. */
    public function end(Authenticatable&Model $user): bool
    {
        $key = UserKey::of($user);
        $ip = request()->ip();
        $ended = false;
        foreach ($this->panels->all() as $panel) {
            if ($panel->programs->hasTokens) {
                foreach ($this->tokens->of($panel->id, $user)->where('expires_at', '>', Date::now())->get() as $token) {
                    if ($this->tokens->of($panel->id, $user)->whereKey($token->id)->delete() !== 0) {
                        Dispatch::event(new AccessTokenRevoked($panel->id, $key->id, $key->id, $token->id, $token->name, $ip));
                        $ended = true;
                    }
                }
            }
            if ($panel->programs->oauth !== null) {
                $server = $this->app->make(AuthorizationServer::class, ['panel' => $panel]);
                foreach ($server->connections($key)->unique('oauth_client_id') as $consent) {
                    $client = $server->disconnect($key, $consent->oauth_client_id);
                    if ($client !== null) {
                        Dispatch::event(new AiClientRevoked($panel->id, $key->id, $key->id, $client->client_id, $client->name, $ip));
                        $ended = true;
                    }
                }
            }
        }

        return $ended;
    }
}
