
DROP SCHEMA IF EXISTS rec CASCADE;
CREATE SCHEMA rec;

CREATE DOMAIN rec.id AS text
CHECK (char_length(VALUE) = 10);

CREATE TYPE rec.visibility AS ENUM(
    'private',
    'public'
);

CREATE TYPE rec.privilage AS ENUM(
    'read',
    'read&write',
    'admin'
);

CREATE TYPE rec.ticket_status AS ENUM(
    'open',
    'close'
);

CREATE TYPE rec.proposal_status AS ENUM(
    'open',
    'close',
    'merged'
);

CREATE TYPE rec.proposal_review_state AS ENUM(
    'pending',
    'approved',
    'changes_requested'
);

CREATE TABLE rec.users (
    id rec.id PRIMARY KEY,
    username text UNIQUE NOT NULL,
    email text UNIQUE,
    password_hash text,
    display_name text,
    bio text,
    is_active bool NOT NULL DEFAULT true,
    failed_login_count int NOT NULL DEFAULT 0,
    locked_until timestamptz,
    last_active timestamptz NOT NULL DEFAULT now(),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT username_length CHECK (LENGTH(username) BETWEEN 1 AND 80),
    CONSTRAINT display_name_length CHECK (LENGTH(display_name) BETWEEN 1 AND 80),
    CONSTRAINT bio_length CHECK (LENGTH(bio) <= 1000)
);

CREATE TABLE rec.access_tokens (
    id rec.id PRIMARY KEY,
    user_id rec.id NOT NULL,
    name text,
    token_hash text,
    scope text,
    last_used_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz,
    revoked_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT user_id_fk FOREIGN KEY (user_id) REFERENCES rec.users(id),
    CONSTRAINT name_length CHECK (LENGTH(name) BETWEEN 1 AND 80)
);

CREATE TABLE rec.repositories (
    id rec.id PRIMARY KEY,
    owner_id rec.id NOT NULL,
    name text,
    description text,
    visibility rec.visibility NOT NULL DEFAULT 'private',
    default_branch text DEFAULT 'main',
    storage_path text NOT NULL,
    size_bytes bigint NOT NULL DEFAULT 0,
    number_of_tickets int NOT NULL DEFAULT 0,
    number_of_proposals int NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

	CONSTRAINT owner_id_fk FOREIGN KEY (owner_id) REFERENCES rec.users(id),
    CONSTRAINT repository_name_unique UNIQUE(owner_id, name),
    CONSTRAINT name_length CHECK (LENGTH(name) BETWEEN 1 AND 80),
    CONSTRAINT description_length CHECK (LENGTH(description) <= 1000)
);

CREATE TABLE rec.branches (
    id rec.id PRIMARY KEY,
    repository_id rec.id NOT NULL,
    name text NOT NULL,
    head_save_id rec.id NOT NULL,
    created_by rec.id NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT repository_id_fk FOREIGN KEY (repository_id) REFERENCES rec.repositories(id),
    CONSTRAINT created_by_fk FOREIGN KEY (created_by) REFERENCES rec.users(id),

    CONSTRAINT branch_name_unique UNIQUE(repository_id, name),
    CONSTRAINT name_length CHECK (LENGTH(name) BETWEEN 1 AND 80)
);

CREATE TABLE rec.saves (
    id rec.id PRIMARY KEY,
    repository_id rec.id NOT NULL,
    branch_id rec.id NOT NULL,
    created_by rec.id NOT NULL,
    hash text NOT NULL,
    tree_hash text NOT NULL,
    message text,
    ticket_id rec.id,
    authored_at timestamptz NOT NULL DEFAULT now(),
    indexed_at timestamptz,

    CONSTRAINT repository_id_fk FOREIGN KEY (repository_id) REFERENCES rec.repositories(id),
    CONSTRAINT branch_id_fk FOREIGN KEY (branch_id) REFERENCES rec.branches(id),
    CONSTRAINT created_by_fk FOREIGN KEY (created_by) REFERENCES rec.users(id),

    CONSTRAINT hash_unique UNIQUE(repository_id, hash),
    CONSTRAINT save_message_length CHECK (LENGTH(message) <= 1000)
);

CREATE INDEX repository_authored_at_idx ON rec.saves (repository_id, authored_at);

ALTER TABLE rec.branches
ADD CONSTRAINT head_save_id_fk
FOREIGN KEY (head_save_id) REFERENCES rec.saves(id)
DEFERRABLE INITIALLY DEFERRED;

CREATE TABLE rec.save_parents (
    save_id rec.id NOT NULL,
    parent_save_id rec.id NOT NULL,
    position smallint NOT NULL,

    CONSTRAINT save_parent_pk PRIMARY KEY (save_id, parent_save_id),
    CONSTRAINT save_id_fk FOREIGN KEY (save_id) REFERENCES rec.saves(id),
    CONSTRAINT parent_save_id_fk FOREIGN KEY (parent_save_id) REFERENCES rec.saves(id)
);

CREATE TABLE rec.collaborators (
    repository_id rec.id NOT NULL,
    user_id rec.id NOT NULL,
    privilige rec.privilage NOT NULL,
    invited_by rec.id NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT collaboration_pk PRIMARY KEY (repository_id, user_id),
    CONSTRAINT repository_id_fk FOREIGN KEY (repository_id) REFERENCES rec.repositories(id),
    CONSTRAINT invited_by_fk FOREIGN KEY (invited_by) REFERENCES rec.users(id),
    CONSTRAINT user_id_fk FOREIGN KEY (user_id) REFERENCES rec.users(id)
);

CREATE TABLE rec.stars (
    user_id rec.id NOT NULL,
    repository_id rec.id NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT star_pk PRIMARY KEY (user_id, repository_id),
    CONSTRAINT user_id_fk FOREIGN KEY (user_id) REFERENCES rec.users(id),
    CONSTRAINT repository_id_fk FOREIGN KEY (repository_id) REFERENCES rec.repositories(id)
);

CREATE TABLE rec.labels (
    id rec.id PRIMARY KEY,
    repository_id rec.id NOT NULL,
    name text NOT NULL,
    color_hex text NOT NULL DEFAULT 'FFFFFF',
    description text,

	CONSTRAINT repository_id_fk FOREIGN KEY (repository_id) REFERENCES rec.repositories(id),
    CONSTRAINT repo_label_unique UNIQUE (repository_id, name),
    CONSTRAINT color_hex_length CHECK (LENGTH(color_hex) = 6),
    CONSTRAINT color_hex_format CHECK (color_hex ~ '^[0-9A-Fa-f]{6}$'),
    CONSTRAINT name_length CHECK (LENGTH(name) BETWEEN 1 AND 80),
    CONSTRAINT description_length CHECK (LENGTH(description) <= 1000)
);

CREATE TABLE rec.tickets (
    id rec.id PRIMARY KEY,
    number int NOT NULL,
    repository_id rec.id NOT NULL,
    author_id rec.id NOT NULL,
    title text NOT NULL,
    body text,
    status rec.ticket_status NOT NULL DEFAULT 'open',
    closed_by rec.id,
    closed_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT repository_id_fk FOREIGN KEY (repository_id) REFERENCES rec.repositories(id),
    CONSTRAINT author_id_fk FOREIGN KEY (author_id) REFERENCES rec.users(id),
    CONSTRAINT closed_by_fk FOREIGN KEY (closed_by) REFERENCES rec.users(id),

    CONSTRAINT unique_ticket_number UNIQUE (repository_id, number),
    CONSTRAINT title_length CHECK (LENGTH(title) BETWEEN 1 AND 80),
    CONSTRAINT ticket_body_length CHECK (LENGTH(body) <= 5000),
    CONSTRAINT ticket_number_not_negative CHECK (number > 0)
);

ALTER TABLE rec.saves
ADD CONSTRAINT ticket_id_fk
FOREIGN KEY (ticket_id) REFERENCES rec.tickets(id);

CREATE TABLE rec.ticket_labels (
    ticket_id rec.id NOT NULL,
    label_id rec.id NOT NULL,

    CONSTRAINT ticket_label_pk PRIMARY KEY (ticket_id, label_id),
    CONSTRAINT ticket_id_fk FOREIGN KEY (ticket_id) REFERENCES rec.tickets(id),
    CONSTRAINT label_id_fk FOREIGN KEY (label_id) REFERENCES rec.labels(id)
);

CREATE TABLE rec.ticket_assignees (
    ticket_id rec.id NOT NULL,
    user_id rec.id NOT NULL,

    CONSTRAINT ticket_assignee_pk PRIMARY KEY (ticket_id, user_id),
    CONSTRAINT ticket_id_fk FOREIGN KEY (ticket_id) REFERENCES rec.tickets(id),
    CONSTRAINT user_id_fk FOREIGN KEY (user_id) REFERENCES rec.users(id)
);

CREATE TABLE rec.ticket_comments (
    id rec.id PRIMARY KEY,
    ticket_id rec.id NOT NULL,
    author_id rec.id,
    body text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT ticket_id_fk FOREIGN KEY (ticket_id) REFERENCES rec.tickets(id),
    CONSTRAINT author_id_fk FOREIGN KEY (author_id) REFERENCES rec.users(id)
);

CREATE TABLE rec.proposals (
    id rec.id PRIMARY KEY,
    repository_id rec.id NOT NULL,
    number int NOT NULL,
    author_id rec.id NOT NULL,
    title text NOT NULL,
    body text NOT NULL,
    source_branch_id rec.id NOT NULL,
    target_branch_id rec.id NOT NULL,
    base_save_id rec.id NOT NULL,
    head_save_id rec.id NOT NULL,
    status rec.proposal_status NOT NULL DEFAULT 'open',
    merged_by rec.id,
    merge_save_id rec.id,
    merged_at timestamptz,
    closed_at timestamptz,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT repository_id_fk FOREIGN KEY (repository_id) REFERENCES rec.repositories(id),
    CONSTRAINT author_id_fk FOREIGN KEY (author_id) REFERENCES rec.users(id),
    CONSTRAINT source_branch_id_fk FOREIGN KEY (source_branch_id) REFERENCES rec.branches(id),
    CONSTRAINT target_branch_id_fk FOREIGN KEY (target_branch_id) REFERENCES rec.branches(id),
    CONSTRAINT base_save_id_fk FOREIGN KEY (base_save_id) REFERENCES rec.saves(id),
    CONSTRAINT head_save_id_fk FOREIGN KEY (head_save_id) REFERENCES rec.saves(id),
    CONSTRAINT merged_by_fk FOREIGN KEY (merged_by) REFERENCES rec.users(id),
    CONSTRAINT merge_save_id_fk FOREIGN KEY (merge_save_id) REFERENCES rec.saves(id),

	CONSTRAINT title_length CHECK (LENGTH(title) BETWEEN 1 AND 80),
    CONSTRAINT proposal_unique_number UNIQUE (repository_id, number),
    CONSTRAINT proposal_number_not_negative CHECK (number > 0)
);

CREATE TABLE rec.proposal_comments (
    id rec.id PRIMARY KEY,
    proposal_id rec.id NOT NULL,
    author_id rec.id,
    body text NOT NULL,
    file_path text,
    line_number int,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),

    CONSTRAINT proposal_id_fk FOREIGN KEY (proposal_id) REFERENCES rec.proposals(id),
    CONSTRAINT author_id_fk FOREIGN KEY (author_id) REFERENCES rec.users(id),
    CONSTRAINT proposal_body_length CHECK (LENGTH(body) <= 5000)
);

CREATE TABLE rec.proposal_reviewers (
    proposal_id rec.id NOT NULL,
    reviewer_id rec.id NOT NULL,
    state rec.proposal_review_state NOT NULL DEFAULT 'pending',
    reviewed_at timestamptz,

    CONSTRAINT proposal_reviewer_pk PRIMARY KEY (proposal_id, reviewer_id),
    CONSTRAINT proposal_id_fk FOREIGN KEY (proposal_id) REFERENCES rec.proposals(id),
    CONSTRAINT reviewer_id_fk FOREIGN KEY (reviewer_id) REFERENCES rec.users(id)
);

CREATE TABLE rec.push_events (
    id rec.id PRIMARY KEY,
    repository_id rec.id NOT NULL,
    user_id rec.id NOT NULL,
    branch_id rec.id NOT NULL,
    old_save_id rec.id,
    new_save_id rec.id NOT NULL,
    save_count int NOT NULL,
    pushed_at timestamptz NOT NULL DEFAULT now(),

	CONSTRAINT old_save_id_fk FOREIGN KEY (old_save_id) REFERENCES rec.saves(id),
	CONSTRAINT new_save_id_fk FOREIGN KEY (new_save_id) REFERENCES rec.saves(id),
    CONSTRAINT repository_id_fk FOREIGN KEY (repository_id) REFERENCES rec.repositories(id),
    CONSTRAINT user_id_fk FOREIGN KEY (user_id) REFERENCES rec.users(id),
    CONSTRAINT branch_id_fk FOREIGN KEY (branch_id) REFERENCES rec.branches(id),

    CONSTRAINT saves_supplied CHECK (save_count > 0)
);

CREATE FUNCTION rec.set_updated_at()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END; $$;

DO $$
DECLARE
    t text;
BEGIN
    FOR t IN
        SELECT table_name
        FROM information_schema.columns
        WHERE column_name = 'updated_at'
        AND table_schema = 'rec'
    LOOP
        EXECUTE format(
            'CREATE TRIGGER set_updated_at
             BEFORE UPDATE ON rec.%I
             FOR EACH ROW EXECUTE PROCEDURE rec.set_updated_at()',
            t
        );
    END LOOP;
END;
$$ LANGUAGE 'plpgsql';

CREATE FUNCTION rec.increment_tickets()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    UPDATE rec.repositories
    SET number_of_tickets = number_of_tickets + 1
    WHERE id = NEW.repository_id
    RETURNING number_of_tickets INTO NEW.number;

    IF NOT FOUND THEN
        RAISE EXCEPTION 'No repository found with id %', NEW.repository_id;
    END IF;

    RETURN NEW;
END; $$;

CREATE TRIGGER increment_tickets
BEFORE INSERT ON rec.tickets
FOR EACH ROW EXECUTE PROCEDURE rec.increment_tickets();

CREATE FUNCTION rec.increment_proposals()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    UPDATE rec.repositories
    SET number_of_proposals = number_of_proposals + 1
    WHERE id = NEW.repository_id
    RETURNING number_of_proposals INTO NEW.number;

    IF NOT FOUND THEN
        RAISE EXCEPTION 'No repository found with id %', NEW.repository_id;
    END IF;

    RETURN NEW;
END; $$;

CREATE TRIGGER increment_proposals
BEFORE INSERT ON rec.proposals
FOR EACH ROW EXECUTE PROCEDURE rec.increment_proposals();
