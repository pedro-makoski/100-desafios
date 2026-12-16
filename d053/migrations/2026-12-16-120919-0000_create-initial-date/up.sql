-- Your SQL goes here
CREATE TABLE users (
    id uuid DEFAULT gen_random_uuid(),
    name_user varchar(250) NOT NULL,
    born_date DATE,

    PRIMARY KEY (id)
);

CREATE TABLE teacher (
    user_id uuid,
    area varchar(250),

    PRIMARY KEY (user_id),
    FOREIGN KEY (user_id) REFERENCES users (id)
);

CREATE TABLE aluno (
    classmate_id uuid,
    turm_name varchar(250),
    
    PRIMARY KEY (classmate_id),
    FOREIGN KEY (classmate_id) REFERENCES users (id)
);

CREATE TABLE classmate_teacher (
    classmate_id uuid,
    teacher_id uuid,

    PRIMARY KEY (classmate_id, teacher_id),
    FOREIGN KEY (classmate_id) REFERENCES aluno (classmate_id),
    FOREIGN KEY (teacher_id) REFERENCES teacher (user_id)
);

CREATE TABLE certificate_aluno (
    id uuid DEFAULT gen_random_uuid(),
    owner_certificate varchar(250),
    name_cerficate varchar(250),
    aluno_id uuid,

    PRIMARY KEY (id),
    FOREIGN KEY (aluno_id) REFERENCES aluno (classmate_id)
);