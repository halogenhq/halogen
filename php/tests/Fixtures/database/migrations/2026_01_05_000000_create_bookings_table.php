<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('bookings', function (Blueprint $table) {
            $table->id();
            $table->foreignId('member_id')->nullable()->constrained();
            $table->foreignId('guest_id')->nullable()->constrained('members');
            $table->foreignId('rebooked_id')->nullable()->constrained('bookings');
            $table->string('title');
            $table->string('code')->nullable();
            $table->string('email')->default('');
            $table->string('backup_email')->default('');
            $table->string('postal_code')->nullable();
            $table->string('handle')->nullable();
            $table->boolean('paid')->default(false);
            $table->integer('price')->nullable();
            $table->integer('capacity')->nullable();
            $table->integer('reserved')->nullable();
            $table->timestamp('starts_at')->nullable();
            $table->timestamp('closes_at')->nullable();
            $table->date('announced_on')->nullable();
            $table->json('tags');
            $table->text('remarks')->nullable();
            $table->string('status')->default('new');
            $table->string('pin')->nullable();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('bookings');
    }
};
