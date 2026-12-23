<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Ai\OAuth\AuthorizationServer;
use Halogen\Ai\OAuth\UserKey;
use Halogen\Events\AiClientRevoked;
use Halogen\Http\Catalog;
use Halogen\Http\MemberRecord;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\Status;
use Halogen\Support\Dispatch;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;

/** @internal */
final readonly class AiClientController
{
    public function __construct(private PanelDefinition $panel, private AuthorizationServer $server) {}

    public function destroy(Request $request): RedirectResponse
    {
        return $this->disconnect($request, Auth::user() ?? abort(401));
    }

    /** Of the user whose View page an admin opened. */
    public function destroyOf(Request $request, MemberRecord $member): RedirectResponse
    {
        return $this->disconnect($request, $member->authorized());
    }

    private function disconnect(Request $request, Authenticatable $user): RedirectResponse
    {
        $id = $request->route('client');
        $key = UserKey::of($user);
        // One that the user never let in is a 404.
        $client = (is_string($id) ? $this->server->disconnect($key, $id) : null) ?? abort(404);
        Dispatch::event(new AiClientRevoked($this->panel->id, UserKey::of(Auth::user() ?? abort(401))->id, $key->id, $client->client_id, $client->name, $request->ip()));
        Notification::make(Catalog::current()->message('ai.clients.revoked'))->status(Status::Success)->send();

        return redirect()->back(fallback: $this->panel->url());
    }
}
