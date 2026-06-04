export type Project = {
  id: string;
  name: string;
  genre: string;
  summary: string;
  currentChapter: number;
  rootPath: string;
  createdAt: string;
  updatedAt: string;
};

export type CreateProjectInput = {
  name: string;
  genre: string;
  summary: string;
};

export type UpdateProjectInput = {
  name: string;
  genre: string;
  summary: string;
  currentChapter: number;
};

export type DeleteProjectResult = {
  projectId: string;
  directoryRemoved: boolean;
  message: string;
};
