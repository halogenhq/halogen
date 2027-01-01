<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Post;
use Illuminate\Testing\TestResponse;

use function Pest\Laravel\actingAs;

it('lets a writer share previews while the editor-in-chief has them open', function () {
    $writer = persona(Role::Author);
    $draft = Post::query()->whereBelongsTo(magazine())->whereBelongsTo($writer)->where('published', false)->oldest('id')->firstOrFail();
    $share = fn (): TestResponse => actingAs($writer)->postJson("/admin/forge/posts/{$draft->id}/actions/share-preview");
    $turn = fn (string $way, Role $role): TestResponse => actingAs(persona($role))
        ->postJson("/admin/forge/operations/feature-flags/shared_previews/actions/turn-{$way}-for", ['holder' => "0|{$writer->id}"]);

    // The seed opened them to this one.
    $turn('off', Role::Editor)->assertForbidden();
    $share()->assertRedirect()->assertSessionHasNoErrors();
    $turn('off', Role::Admin)->assertRedirect()->assertSessionHasNoErrors();
    $share()->assertForbidden();
    $turn('on', Role::Admin)->assertRedirect()->assertSessionHasNoErrors();
    $share()->assertRedirect()->assertSessionHasNoErrors();
});
