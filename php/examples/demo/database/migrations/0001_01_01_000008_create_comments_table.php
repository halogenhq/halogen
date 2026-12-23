<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('comments', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('post_id')->index()->constrained()->cascadeOnDelete();
            $table->string('author_name');
            $table->string('author_email');
            $table->text('body');
            $table->string('status', 20)->default('pending');
            $table->string('ip_address', 45)->nullable();
            $table->bigInteger('lock_version')->default(0);
            $table->timestamps();
            $table->softDeletes();

            $table->index(['status', 'deleted_at', 'created_at', 'id', 'post_id']);
            $table->index('created_at');
            $table->index('deleted_at');
        });
    }
};
