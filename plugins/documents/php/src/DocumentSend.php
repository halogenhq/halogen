<?php

declare(strict_types=1);

namespace Halogen\Documents;

use Carbon\CarbonInterface;
use Illuminate\Database\Eloquent\Model;

/**
 * An email that carried a kept document.
 *
 * @property int $id
 * @property int $document_id
 * @property string $recipient
 * @property string|null $sent_by The name of the user who sent it.
 * @property CarbonInterface|null $created_at
 */
final class DocumentSend extends Model
{
    protected $table = 'halogen_document_sends';

    protected $guarded = [];
}
