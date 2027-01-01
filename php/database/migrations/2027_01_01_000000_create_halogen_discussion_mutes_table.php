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
        Schema::create('halogen_discussion_mutes', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $table->string('panel', 64);
            $table->foreignIdFor(UserTable::DiscussionMutes->userModel(), 'user_id')->constrained()->cascadeOnDelete();
            // Null for a user who gets no email of the discussions.
            $table->foreignUlid('thread_id')->nullable()->index()->constrained('halogen_discussion_messages')->cascadeOnDelete();
            $table->timestamp('created_at');
            $table->unique(['user_id', 'panel', 'thread_id']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_discussion_mutes');
    }
};
