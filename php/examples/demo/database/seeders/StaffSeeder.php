<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Enums\Role;
use App\Models\User;
use Halogen\Ai\AccessToken;
use Illuminate\Database\Seeder;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Str;
use Laravel\Pennant\Feature;

final class StaffSeeder extends Seeder
{
    use SeedsRecords;

    // The hash of `forgeadmin-singlecode`, as the panel keeps a recovery code.
    private const string RECOVERY = '1adb12e36f8435c70c1bbce03ce7e70176dea86fbfa6831fc84fe5099859cc0c';

    // The panel requires a second factor of the admin and the editor, whose codes a browser test computes from these.
    private const array STAFF = [
        ['name' => 'Linh Tran', 'email' => 'test@example.com', 'role' => Role::Admin, 'locale' => 'en', 'bio' => 'Editor-in-chief of The Forge, and its first writer.', 'app_authentication_secret' => 'KRUGKICGN5ZGOZJ2EBGGS3TIEBKHEYLO', 'app_authentication_recovery_codes' => [self::RECOVERY]],
        ['name' => 'Minh Nguyen', 'email' => 'editor@example.com', 'role' => Role::Editor, 'locale' => 'vi', 'bio' => 'Edits the News and Tutorials sections.', 'app_authentication_secret' => 'KRUGKICGN5ZGOZJ2EBGWS3TIEBHGO6LO'],
        ['name' => 'An Pham', 'email' => 'author@example.com', 'role' => Role::Author, 'locale' => 'en', 'bio' => 'Staff writer on databases and the web.', 'avatar' => 'avatars/an-pham.png'],
        ['name' => 'Bao Le', 'email' => 'contributor@example.com', 'role' => Role::Contributor, 'locale' => 'vi', 'bio' => 'Freelance writer in Da Nang, on Rust and WebAssembly.', 'avatar' => 'avatars/bao-le.png'],
        ['name' => 'Chi Vo', 'email' => 'moderator@example.com', 'role' => Role::Moderator, 'locale' => 'vi', 'bio' => "Runs the comments, the meetups and the newsletter's audience."],
        ['name' => 'Dung Hoang', 'email' => 'viewer@example.com', 'role' => Role::Viewer, 'locale' => 'en', 'timezone' => 'Europe/Berlin'],
        ['name' => 'Hai Do', 'email' => 'invited@example.com', 'role' => Role::Author, 'locale' => 'en', 'email_verified_at' => null],
    ];

    public function run(): void
    {
        $password = Hash::make('password');
        foreach (self::STAFF as $index => $member) {
            $joined = $this->at(-720 + $index * 30, 9);
            User::query()->create(['email_verified_at' => $joined, ...$member, 'password' => $password, 'created_at' => $joined]);
        }
        $this->forgetToken($this->member('contributor@example.com'));
        // The editor-in-chief opened the preview links to one writer so far.
        Feature::for($this->member('author@example.com'))->activate('shared_previews');
    }

    /**
     * What a freelancer made for a script on his old laptop and forgot, which still writes his posts for ten days, until an admin
     * revokes it from his Staff page.
     */
    private function forgetToken(User $writer): void
    {
        $made = $this->at(-80, 8);
        AccessToken::query()->forceCreate([
            'id' => Str::lower((string) Str::ulid($made)),
            'panel' => 'admin',
            'tokenable_type' => $writer->getMorphClass(),
            'tokenable_id' => $writer->id,
            'name' => 'Old laptop script',
            'token' => '792817c2ec3a4359de8f47ce781aa6d992369476f0cdbc5901ae72380b09d4db',
            'abilities' => ['read:posts', 'write:posts'],
            'expires_at' => $this->at(10, 8),
            'last_used_at' => $this->at(-61, 23, 40),
            'created_at' => $made,
        ]);
    }
}
