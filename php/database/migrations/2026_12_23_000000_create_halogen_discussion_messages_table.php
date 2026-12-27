<?php

declare(strict_types=1);

use Halogen\Eloquent\UserTable;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_discussion_messages', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            // MySQL and MariaDB index a key of 3,072 bytes at most.
            $table->string('panel', 64);
            $table->string('context_type', 128);
            $table->string('context_key');
            $table->ulid('parent_id')->nullable()->index();
            $table->foreignIdFor(UserTable::Discussions->userModel(), 'user_id')->nullable()->constrained()->nullOnDelete();
            $table->text('body');
            $table->json('mentions');
            // Of the assistant's answers alone.
            $table->ulid('answers_id')->nullable();
            $table->string('answer_status', 16)->nullable();
            $table->json('answer_read')->nullable();
            $table->timestamp('edited_at')->nullable();
            $table->timestamp('deleted_at')->nullable();
            $table->timestamp('created_at');
            $table->index(['panel', 'context_type', 'context_key', 'id'], 'halogen_discussion_messages_context_index');
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_discussion_messages');
    }
};
