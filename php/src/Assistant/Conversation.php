<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Support\Carbon;

/**
 * A user's conversation with a panel's assistant.
 *
 * @property string $id
 * @property string $panel The panel's ID, with the tenant's key after it.
 * @property int|string $user_id
 * @property string $title
 * @property string|null $running_message_id The answer that runs or waits for the user.
 * @property Carbon $last_message_at
 * @property Carbon|null $created_at
 * @property Carbon|null $updated_at
 */
#[Guarded([])]
final class Conversation extends Model
{
    use HasUlids;

    protected $table = 'halogen_conversations';

    /** @return HasMany<ConversationMessage, $this> */
    public function messages(): HasMany
    {
        return $this->hasMany(ConversationMessage::class)->orderBy('position');
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['title' => 'encrypted', 'last_message_at' => 'datetime'];
    }
}
